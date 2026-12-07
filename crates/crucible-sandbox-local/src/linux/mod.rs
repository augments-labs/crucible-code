//! Verified system-Bubblewrap Linux backend.

mod broker;
mod command;
mod fd;
mod generations;
mod materialize;
mod network;
mod probe;
mod projection;
mod transaction;

#[cfg(test)]
mod escape_tests;
#[cfg(test)]
mod guardrail_tests;
#[cfg(test)]
mod observe_tests;
#[cfg(test)]
mod publication_tests;
#[cfg(test)]
mod resource_tests;
#[cfg(test)]
mod startup_tests;
#[cfg(test)]
mod tests;

use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

use crucible_http::ProxyEnv;
use crucible_runtime::BoxFuture;
use crucible_sandbox::{
    SandboxBackendIdentity, SandboxCapabilities, SandboxCleanup, SandboxCommand,
    SandboxCommandStage, SandboxError, SandboxFactKind, SandboxFailureKind, SandboxFailurePhase,
    SandboxFilesystemAccess, SandboxGuardrailDecision, SandboxInspection, SandboxInvocationMode,
    SandboxLaunch, SandboxLifecycle, SandboxProcess, SandboxRead, SandboxRequest, SandboxSession,
    confined_inspection,
};

use super::process::{MAX_LOCAL_COMMANDS, Reservation};

pub use broker::CANCEL_GRACE;
pub(crate) use broker::hold_broker_directory;
pub(crate) use command::RUNTIME_DIRECTORIES;
pub(super) use projection::BoundedPublication;

pub(super) fn probe(
    excluded: &[&Path],
) -> Result<(SandboxBackendIdentity, SandboxCapabilities), SandboxError> {
    let backend = probe::Bwrap::find(excluded)?;
    let _broker = broker::Broker::find(excluded)?;
    Ok((backend.identity().clone(), backend.capabilities().clone()))
}

/// The backend [`prepare`] would use, found by the trust checks it applies and
/// started neither for itself nor for its broker.
pub(super) fn observe(excluded: &[&Path]) -> Result<crate::SandboxObservation, SandboxError> {
    let backend = probe::locate(excluded)?;
    let _broker = broker::Broker::find(excluded)?;
    Ok(backend.leaving(
        "whether Bubblewrap starts and can make its namespaces on this host, and whether each root passes the checks a command's preparation makes. Whether Bubblewrap lists --size, which a disk ceiling is mounted with, is read only by a preparation, so disk_limit shows unsupported here whatever this host's Bubblewrap lists, and a preparation decides it",
    ))
}

/// The claim the conformance tests and the published matrix read: this
/// backend's, on a host whose Bubblewrap lists `--size`.
///
/// The live claim follows the probe, which reads that from the Bubblewrap a
/// preparation finds, so a Bubblewrap without it claims no disk ceiling.
#[cfg(test)]
pub(super) fn declared_capabilities() -> SandboxCapabilities {
    probe::capabilities(true)
}

pub(super) fn prepare(
    request: SandboxRequest,
    active: Arc<AtomicUsize>,
    runtime: Option<tokio::runtime::Handle>,
    publications: BoundedPublication,
    upstream: Arc<ProxyEnv>,
) -> Result<Box<dyn SandboxSession>, SandboxError> {
    let excluded: Vec<_> = request
        .policy()
        .filesystem()
        .iter()
        .filter(|rule| rule.access() == SandboxFilesystemAccess::ReadWrite)
        .map(crucible_sandbox::SandboxFilesystemRule::path)
        .collect();
    let backend = probe::Bwrap::find(&excluded)?;
    let broker = broker::Broker::find(&excluded)?;
    request.negotiate(backend.capabilities())?;
    let view = command::prepare(&request)?;

    let inspection = confined_inspection(
        backend.identity().clone(),
        backend.capabilities().clone(),
        &request,
    )?;
    request.audit().record(
        request.id(),
        SandboxFactKind::Negotiated(Box::new(inspection.clone())),
    )?;
    let registry = transaction::RegistryLease::acquire(&request)?;
    transaction::RegistryLease::reconcile(&registry).map_err(|source| {
        SandboxError::BackendUnavailable {
            reason: format!(
                "stale sandbox lifecycle requires recovery or quarantine review: {source}"
            )
            .into(),
        }
    })?;
    drop(registry);
    // Writers under test run one at a time, in this process and across the test
    // processes of this checkout, as those tests assume. Taken here, after the
    // registry is let go and before anything a test times, since it may wait out
    // another process's tests, and carried with the command until its process is
    // let go.
    #[cfg(test)]
    let serial = if request
        .policy()
        .filesystem()
        .iter()
        .any(|rule| rule.access() == SandboxFilesystemAccess::ReadWrite)
        || request
            .manifest()
            .entries()
            .iter()
            .any(|entry| entry.access() == Some(SandboxFilesystemAccess::ReadWrite))
    {
        Some(transaction::TestSerialLease::acquire().map_err(|_| {
            SandboxError::BackendUnavailable {
                reason: "sandbox test writer coordination is unavailable".into(),
            }
        })?)
    } else {
        None
    };

    let maximum = request
        .policy()
        .limits()
        .concurrent_commands
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or(MAX_LOCAL_COMMANDS);
    let reservation = Reservation::take(active, maximum)?;
    request.audit().record(
        request.id(),
        SandboxFactKind::Lifecycle(SandboxLifecycle::Prepared),
    )?;

    Ok(Box::new(LinuxSession {
        request,
        backend,
        broker,
        inspection,
        reservation: Some(reservation),
        runtime,
        publications,
        view,
        materialization: None,
        materialized: false,
        transferred: false,
        upstream,
        #[cfg(test)]
        serial,
    }))
}

struct LinuxSession {
    request: SandboxRequest,
    backend: probe::Bwrap,
    broker: broker::Broker,
    inspection: SandboxInspection,
    reservation: Option<Reservation>,
    /// Where each command's status is watched.
    runtime: Option<tokio::runtime::Handle>,
    /// Where each command's ending is written.
    publications: BoundedPublication,
    view: command::View,
    materialization: Option<materialize::Materialization>,
    materialized: bool,
    transferred: bool,
    /// The proxy settings each command's allowed traffic is routed by.
    upstream: Arc<ProxyEnv>,
    #[cfg(test)]
    serial: Option<transaction::TestSerialLease>,
}

impl SandboxSession for LinuxSession {
    fn inspection(&self) -> &SandboxInspection {
        &self.inspection
    }

    fn materialize(&mut self) -> BoxFuture<'_, Result<(), SandboxError>> {
        Box::pin(async move {
            if self.materialized {
                return Ok(());
            }
            self.materialization = match materialize::commit(&self.request) {
                Ok(materialization) => materialization,
                Err(problem) => {
                    self.request.audit().record(
                        self.request.id(),
                        SandboxFactKind::Failed {
                            phase: SandboxFailurePhase::Materialize,
                            kind: problem.failure_kind(),
                        },
                    )?;
                    return Err(problem);
                }
            };
            self.materialized = true;
            self.request.audit().record(
                self.request.id(),
                SandboxFactKind::Lifecycle(SandboxLifecycle::Materialized),
            )?;
            Ok(())
        })
    }

    fn stage<'a>(
        mut self: Box<Self>,
        command: SandboxCommand,
    ) -> BoxFuture<'a, Result<Box<dyn SandboxLaunch>, SandboxError>>
    where
        Self: 'a,
    {
        Box::pin(async move {
            if !self.materialized {
                self.request.audit().record(
                    self.request.id(),
                    SandboxFactKind::Failed {
                        phase: SandboxFailurePhase::Start,
                        kind: SandboxFailureKind::Materialization,
                    },
                )?;
                return Err(SandboxError::Materialization {
                    problem: "session was not materialized before start".into(),
                    source: None,
                });
            }
            for stage in [
                SandboxCommandStage::Requested,
                SandboxCommandStage::Effective,
            ] {
                let decision = self.request.policy().commands().evaluate(&command, stage);
                self.request.audit().record(
                    self.request.id(),
                    SandboxFactKind::Guardrail { stage, decision },
                )?;
                if decision != SandboxGuardrailDecision::Allowed {
                    self.request.audit().record(
                        self.request.id(),
                        SandboxFactKind::Failed {
                            phase: SandboxFailurePhase::Start,
                            kind: SandboxFailureKind::Guardrail,
                        },
                    )?;
                    return Err(SandboxError::Guardrail);
                }
            }
            let projection = match projection::Projection::prepare(
                &self.request,
                &self.view,
                self.materialization.as_ref(),
            ) {
                Ok(projection) => projection,
                Err(problem) => {
                    self.record_start_failure(&problem)?;
                    return Err(problem);
                }
            };
            let network_socket = projection.network_socket();
            // From this point one owner covers every resource acquired before
            // spawn. Its cleanup proves network and materialization first, then
            // resolves the projection and admission. No early return can silently
            // drop evidence or infer Complete from only the session's fields.
            let mut launch = LinuxLaunch {
                process: None,
                stop_mark: None,
                projection: Some(projection),
                publications: self.publications.clone(),
                network: None,
                materialization: self.materialization.take(),
                reservation: self.reservation.take(),
                status_channel: None,
                inspection: self.inspection.clone(),
                audit: self.request.audit().clone(),
                sandbox: self.request.id(),
                invocation: self.request.invocation_mode(),
                call_result_key: self.request.call_result_key(),
                owner_transferred: false,
                released: false,
                #[cfg(test)]
                serial: self.serial.take(),
            };
            self.transferred = true;
            launch.network = match self.request.policy().network() {
                crucible_sandbox::SandboxNetworkPolicy::Domains(policy) => {
                    match super::network::Mediator::unix(
                        &network_socket,
                        policy.clone(),
                        self.request.id(),
                        self.request.policy().limits().command_time,
                        Arc::clone(&self.upstream),
                    ) {
                        Ok(mediator) => Some(mediator),
                        Err(source) => {
                            let problem = SandboxError::Spawn(source);
                            launch.startup_failed(&problem);
                            return Err(problem);
                        }
                    }
                }
                crucible_sandbox::SandboxNetworkPolicy::Closed => None,
            };
            let proxy_socket = launch
                .network
                .as_ref()
                .map(|_| {
                    network::SocketMount::open(
                        &network_socket,
                        std::path::Path::new(network::PROXY_PATH),
                    )
                })
                .transpose();
            let proxy_socket = match proxy_socket {
                Ok(socket) => socket,
                Err(problem) => {
                    launch.startup_failed(&problem);
                    return Err(problem);
                }
            };
            let status_channel = match broker::StatusChannel::pair() {
                Ok(channel) => channel,
                Err(source) => {
                    let problem = SandboxError::Spawn(source);
                    launch.startup_failed(&problem);
                    return Err(problem);
                }
            };
            let status_descriptor = match status_channel.descriptor() {
                Ok(descriptor) => descriptor,
                Err(source) => {
                    let problem = SandboxError::Spawn(source);
                    launch.startup_failed(&problem);
                    return Err(problem);
                }
            };
            let canceller = match status_channel.canceller() {
                Ok(canceller) => canceller,
                Err(source) => {
                    let problem = SandboxError::Spawn(source);
                    launch.startup_failed(&problem);
                    return Err(problem);
                }
            };
            launch.status_channel = Some(status_channel);
            let process = match command::build(command::Plan {
                backend: &self.backend,
                broker: &self.broker,
                request: &self.request,
                command: &command,
                view: &self.view,
                materialization: launch.materialization.as_ref(),
                projection: launch.projection.as_ref(),
                status_descriptor,
                network: launch.network.as_ref(),
                proxy_socket: proxy_socket.as_ref(),
            }) {
                Ok(process) => process,
                Err(problem) => {
                    launch.startup_failed(&problem);
                    return Err(problem);
                }
            };
            let Some(reservation) = launch.reservation.take() else {
                let problem = SandboxError::Concurrency;
                launch.startup_failed(&problem);
                return Err(problem);
            };
            let (stage, materialization_sources) = launch
                .materialization
                .take()
                .map(materialize::Materialization::split)
                .map_or((None, Vec::new()), |(stage, sources)| {
                    (Some(stage), sources)
                });
            let spawned = super::process::spawn_marked(
                process,
                super::process::SpawnPlan {
                    network: launch.network.take(),
                    inspection: self.inspection.clone(),
                    reservation,
                    stage,
                    limits: self.request.policy().limits(),
                    audit: self.request.audit().clone(),
                    sandbox: self.request.id(),
                    audit_started: false,
                    audit_cleanup: false,
                    invocation: self.request.invocation_mode(),
                    call_result_key: self.request.call_result_key(),
                    canceller: Some(canceller),
                    runtime: self.runtime.clone(),
                    speech: command.speech(),
                    startup_input: None,
                    credentials: super::process::credential_values(command.environment()),
                },
            );
            if let Some(status_channel) = launch.status_channel.as_mut() {
                status_channel.close_writer();
            }
            drop(materialization_sources);
            // Materialization and admission already belong to spawn's process
            // owner; the launch now owns the distinct projection and journal.
            // Session Drop must not infer Complete from its emptied fields.
            self.transferred = true;
            match spawned {
                Ok((process, stop_mark)) => {
                    launch.process = Some(process);
                    launch.stop_mark = Some(stop_mark);
                }
                Err(problem) => {
                    launch.startup_failed(&problem);
                    return Err(problem);
                }
            }
            Ok(Box::new(launch) as Box<dyn SandboxLaunch>)
        })
    }
}

struct LinuxLaunch {
    process: Option<Box<dyn SandboxProcess>>,
    stop_mark: Option<super::process::StopMark>,
    projection: Option<projection::Projection>,
    publications: BoundedPublication,
    network: Option<super::network::Mediator>,
    materialization: Option<materialize::Materialization>,
    reservation: Option<Reservation>,
    status_channel: Option<broker::StatusChannel>,
    inspection: SandboxInspection,
    audit: crucible_sandbox::SandboxAudit,
    sandbox: crucible_types::SandboxId,
    invocation: SandboxInvocationMode,
    call_result_key: Option<crucible_storage::CallResultKey>,
    owner_transferred: bool,
    released: bool,
    #[cfg(test)]
    serial: Option<transaction::TestSerialLease>,
}

impl SandboxLaunch for LinuxLaunch {
    fn inspection(&self) -> &SandboxInspection {
        &self.inspection
    }

    fn transfer_owner(&mut self) -> Result<(), SandboxError> {
        if self.invocation == SandboxInvocationMode::Foreground || self.owner_transferred {
            return Err(SandboxError::Lifecycle(std::io::Error::other(
                "sandbox background ownership transfer is invalid",
            )));
        }
        self.audit.record(
            self.sandbox,
            SandboxFactKind::Lifecycle(SandboxLifecycle::OwnerTransferred),
        )?;
        self.owner_transferred = true;
        Ok(())
    }

    fn release<'a>(
        mut self: Box<Self>,
    ) -> BoxFuture<'a, Result<Box<dyn SandboxProcess>, SandboxError>>
    where
        Self: 'a,
    {
        Box::pin(async move {
            if self.process.is_none() {
                return Err(SandboxError::Lifecycle(std::io::Error::other(
                    "sandbox process scope is unavailable before release",
                )));
            }
            if self.status_channel.is_none() {
                return Err(SandboxError::Lifecycle(std::io::Error::other(
                    "sandbox release channel is unavailable",
                )));
            }
            let Some(mut process) = self.process.take() else {
                return Err(SandboxError::Lifecycle(std::io::Error::other(
                    "sandbox process scope is unavailable before release",
                )));
            };
            if let Some(projection) = self.projection.as_mut()
                && let Err(source) = projection.record(transaction::Record::ReleaseIntent)
            {
                self.refuse_and_cleanup(process.as_mut());
                return Err(SandboxError::Lifecycle(source));
            }
            if let Err(source) = self.audit.record(
                self.sandbox,
                SandboxFactKind::Lifecycle(SandboxLifecycle::ReleaseIntent),
            ) {
                self.refuse_and_cleanup(process.as_mut());
                return Err(SandboxError::Audit(source));
            }
            if self.invocation != SandboxInvocationMode::Foreground && !self.owner_transferred {
                self.refuse_and_cleanup(process.as_mut());
                return Err(SandboxError::Lifecycle(std::io::Error::other(
                    "background sandbox has no application cleanup owner",
                )));
            }
            if self.invocation != SandboxInvocationMode::Foreground
                && let Some(projection) = self.projection.as_mut()
                && let Err(source) = projection.record(transaction::Record::OwnerTransferred)
            {
                self.refuse_and_cleanup(process.as_mut());
                return Err(SandboxError::Lifecycle(source));
            }
            let ready = self.status_channel.as_mut().map_or_else(
                || Err(io::Error::other("sandbox release channel is unavailable")),
                broker::StatusChannel::attest_ready,
            );
            if let Err(source) = ready {
                self.refuse_and_cleanup(process.as_mut());
                let said = drain_launcher_stderr(process.as_mut());
                let problem = refused_launch(source, &said);
                let _ = self.audit.record(
                    self.sandbox,
                    SandboxFactKind::Failed {
                        phase: SandboxFailurePhase::Start,
                        kind: problem.failure_kind(),
                    },
                );
                return Err(problem);
            }
            if let Some(projection) = self.projection.as_mut()
                && let Err(source) = projection.record(transaction::Record::GoSentOrAmbiguous)
            {
                self.refuse_and_cleanup(process.as_mut());
                return Err(SandboxError::Lifecycle(source));
            }
            let released = self.status_channel.as_mut().map_or_else(
                || Err(io::Error::other("sandbox release channel is unavailable")),
                broker::StatusChannel::send_go,
            );
            if let Err(source) = released {
                self.rollback_and_cleanup(process.as_mut());
                return Err(SandboxError::Lifecycle(source));
            }
            for lifecycle in [
                SandboxLifecycle::CommandReleased,
                SandboxLifecycle::CommandStarted,
            ] {
                if let Err(source) = self
                    .audit
                    .record(self.sandbox, SandboxFactKind::Lifecycle(lifecycle))
                {
                    self.rollback_and_cleanup(process.as_mut());
                    return Err(SandboxError::Audit(source));
                }
            }
            let Some(status_channel) = self.status_channel.take() else {
                self.rollback_and_cleanup(process.as_mut());
                return Err(SandboxError::Lifecycle(io::Error::other(
                    "sandbox release channel is unavailable",
                )));
            };
            self.released = true;
            let wrapped = projection::wrap(
                process,
                projection::ProcessPlan {
                    projection: self.projection.take(),
                    publications: self.publications.clone(),
                    status_channel,
                    stop_mark: self.stop_mark.take(),
                    audit: self.audit.clone(),
                    sandbox: self.sandbox,
                    invocation: self.invocation,
                    call_result_key: self.call_result_key,
                    #[cfg(test)]
                    serial: self.serial.take(),
                },
            );
            wrapped.map_err(SandboxError::Lifecycle)
        })
    }
}

impl Drop for LinuxLaunch {
    fn drop(&mut self) {
        if self.released {
            return;
        }
        if let Some(mut process) = self.process.take() {
            self.refuse_and_cleanup(process.as_mut());
        } else {
            self.status_channel.take();
            self.finish_cleanup(false);
        }
    }
}

impl LinuxLaunch {
    fn startup_failed(&mut self, problem: &SandboxError) {
        let _ = self.audit.record(
            self.sandbox,
            SandboxFactKind::Failed {
                phase: SandboxFailurePhase::Start,
                kind: problem.failure_kind(),
            },
        );
        // Spawn preserves its original error only after proved cleanup. A
        // Lifecycle error retains evidence through the existing refusal path.
        let network_cleaned = self.stop_network();
        let materialization_cleaned = self.cleanup_materialization();
        let cleanup_proved = !matches!(problem, SandboxError::Lifecycle(_))
            && network_cleaned
            && materialization_cleaned;
        let _ = self.record_refusal(cleanup_proved);
        self.finish_cleanup_after_preprojection(
            cleanup_proved,
            network_cleaned,
            materialization_cleaned,
        );
    }

    fn record_refusal(&mut self, stopped: bool) -> io::Result<()> {
        let journaled = self
            .projection
            .as_mut()
            .map_or(Ok(()), |projection| projection.refuse(stopped));
        let lifecycle = if stopped && journaled.is_ok() {
            SandboxLifecycle::Refused
        } else {
            if let Some(projection) = self.projection.as_mut() {
                projection.retain_evidence();
            }
            SandboxLifecycle::Quarantined
        };
        let audited = self
            .audit
            .record(self.sandbox, SandboxFactKind::Lifecycle(lifecycle))
            .map_err(io::Error::other);
        journaled.and(audited)
    }

    fn refuse_and_cleanup(&mut self, process: &mut dyn SandboxProcess) {
        // Whether the scope was reaped is read from the inspection below, which
        // a stop that failed leaves short of complete.
        let _ = process.stop_sync();
        let scope_reaped = process.inspection().cleanup() == SandboxCleanup::Complete;
        let _ = self.record_refusal(scope_reaped);
        self.finish_cleanup(scope_reaped);
    }

    fn rollback_and_cleanup(&mut self, process: &mut dyn SandboxProcess) {
        let _ = process.stop_sync();
        let scope_reaped = process.inspection().cleanup() == SandboxCleanup::Complete;
        let rolled_back = self
            .projection
            .as_mut()
            .map_or(Ok(()), |projection| projection.abort(scope_reaped));
        let lifecycle = if scope_reaped && rolled_back.is_ok() {
            SandboxLifecycle::RolledBack
        } else {
            if let Some(projection) = self.projection.as_mut() {
                projection.retain_evidence();
            }
            SandboxLifecycle::Quarantined
        };
        let _ = self
            .audit
            .record(self.sandbox, SandboxFactKind::Lifecycle(lifecycle))
            .map_err(io::Error::other);
        self.finish_cleanup(scope_reaped);
    }

    fn finish_cleanup(&mut self, scope_reaped: bool) {
        let network_cleaned = self.stop_network();
        let materialization_cleaned = self.cleanup_materialization();
        self.finish_cleanup_after_preprojection(
            scope_reaped && network_cleaned && materialization_cleaned,
            network_cleaned,
            materialization_cleaned,
        );
    }

    /// Stops the command's mediator within its bound, disposing the private
    /// socket pathname either way. A mediator that did not stop in time
    /// answers failed cleanup rather than a silent success, and the launch
    /// retains its projection evidence for quarantine review.
    fn stop_network(&mut self) -> bool {
        let cleaned = self
            .network
            .as_mut()
            .map_or(Ok(()), super::network::Mediator::stop)
            .is_ok();
        if cleaned {
            self.network.take();
        } else if let Some(projection) = self.projection.as_mut() {
            projection.retain_evidence();
        }
        cleaned
    }

    fn cleanup_materialization(&mut self) -> bool {
        let cleaned = self
            .materialization
            .as_mut()
            .map_or(Ok(()), materialize::Materialization::cleanup)
            .is_ok();
        if cleaned {
            self.materialization.take();
        } else if let Some(projection) = self.projection.as_mut() {
            projection.retain_evidence();
        }
        cleaned
    }

    fn finish_cleanup_after_preprojection(
        &mut self,
        scope_reaped: bool,
        network_cleaned: bool,
        materialization_cleaned: bool,
    ) {
        self.status_channel.take();
        let projection_cleanup = self
            .projection
            .as_mut()
            .map_or(Ok(()), projection::Projection::cleanup);
        let projection_cleaned = projection_cleanup.is_ok();
        if projection_cleaned {
            self.projection.take();
        }
        self.reservation.take();
        let cleanup =
            if scope_reaped && network_cleaned && projection_cleaned && materialization_cleaned {
                SandboxCleanup::Complete
            } else {
                SandboxCleanup::Failed
            };
        let _ = self
            .audit
            .record(self.sandbox, SandboxFactKind::Cleanup(cleanup));
        self.released = true;
    }
}

impl LinuxSession {
    fn record_start_failure(&self, problem: &SandboxError) -> Result<(), SandboxError> {
        self.request.audit().record(
            self.request.id(),
            SandboxFactKind::Failed {
                phase: SandboxFailurePhase::Start,
                kind: problem.failure_kind(),
            },
        )?;
        Ok(())
    }
}

impl Drop for LinuxSession {
    fn drop(&mut self) {
        if !self.transferred {
            let cleanup = self
                .materialization
                .as_mut()
                .map_or(Ok(()), materialize::Materialization::cleanup);
            self.reservation.take();
            if cleanup.is_ok() {
                self.materialization.take();
            }
            let cleanup = if cleanup.is_ok() {
                SandboxCleanup::Complete
            } else {
                SandboxCleanup::Failed
            };
            let _ = self
                .request
                .audit()
                .record(self.request.id(), SandboxFactKind::Cleanup(cleanup));
        }
    }
}

impl std::fmt::Debug for LinuxSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LinuxSession")
            .field("inspection", &self.inspection)
            .field("materialized", &self.materialized)
            .finish_non_exhaustive()
    }
}

/// How much of the launcher's stderr a refused launch may quote.
const MAX_LAUNCHER_DIAGNOSTIC_BYTES: usize = 512;

/// The error a launch whose status channel closed before READY is refused
/// with, given what the launcher left on stderr.
///
/// Before READY that stream holds what Bubblewrap wrote, what the dynamic
/// loader wrote while starting Bubblewrap or the broker, and what the broker's
/// runtime wrote reporting a panic or an abort. The broker prints nothing else
/// there: it refuses through the status channel, which `attest_ready` turns
/// into the channel error itself. The loader writes when a start fails, and
/// can also write when one succeeds, for example under an environment entry
/// setting `LD_DEBUG` or naming an `LD_PRELOAD` object that does not exist,
/// so the words are usually why the launch ended but not always. The command
/// has not run, because it starts only after GO. Unread, that stream dies
/// with the process, so what it holds is quoted as it was, bounded and on one
/// line, and a system Bubblewrap that rejects an option names the option.
/// Where the part of it that could be read and quoted is only whitespace, the
/// channel error stays the lifecycle failure it was; otherwise that error, a
/// broker's refusal among them, is the source beneath the words.
fn refused_launch(source: io::Error, launcher_said: &[u8]) -> SandboxError {
    let truncated = launcher_said.len() > MAX_LAUNCHER_DIAGNOSTIC_BYTES;
    let quoted = launcher_said
        .get(..MAX_LAUNCHER_DIAGNOSTIC_BYTES)
        .unwrap_or(launcher_said);
    let one_line = String::from_utf8_lossy(quoted)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if one_line.is_empty() {
        return SandboxError::Lifecycle(source);
    }
    let suffix = if truncated { " (truncated)" } else { "" };
    SandboxError::LaunchRefused {
        said: format!("{one_line}{suffix}").into(),
        source,
    }
}

/// What a stopped launcher left on stderr, up to the quotable bound.
fn drain_launcher_stderr(process: &mut dyn SandboxProcess) -> Vec<u8> {
    let Some(mut stderr) = process.take_stderr() else {
        return Vec::new();
    };
    let mut said = Vec::new();
    let mut buffer = [0_u8; MAX_LAUNCHER_DIAGNOSTIC_BYTES];
    while said.len() <= MAX_LAUNCHER_DIAGNOSTIC_BYTES {
        let count = match stderr.read_ready(&mut buffer) {
            Ok(
                SandboxRead::Bytes(count)
                | SandboxRead::Limited {
                    retained: count, ..
                },
            ) if count > 0 => count,
            _ => break,
        };
        said.extend_from_slice(buffer.get(..count).unwrap_or(&buffer));
    }
    said
}
