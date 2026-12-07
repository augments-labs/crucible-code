//! Which provider a run lands on, and what each one is known to offer.

use crucible_provider::HttpTurns;
use crucible_types::{Modality, PricingDate, PromptCacheRetentionClass, PromptCacheSupport};

use super::*;
use crate::sample::Sample;

/// A date every compiled pricing record is already effective on.
const REVIEWED: PricingDate = PricingDate::new(2026, 9, 6);

#[test]
fn startup_distinguishes_no_credential_from_an_unselected_provider() {
    assert_eq!(unasked(None, false), NOTHING_TO_ASK);
    assert_eq!(unasked(None, true), NO_PROVIDER_CHOSEN);
    assert_eq!(unasked(Some(first().name), true), NO_MODEL_CHOSEN);
}

/// `/login` is where nothing is set up, and what it offers there is the way on:
/// an account, a key, or an installed coding agent, each of which leaves the
/// conversation asking a model without a `/model` first. The sentence names the
/// agent route as `/login` words it, and does not send anyone to `/model`
/// after a login that has already taken one.
#[test]
fn nothing_to_ask_names_the_agent_route_and_no_model_to_choose_after_it() {
    assert!(
        NOTHING_TO_ASK.contains("Use /login"),
        "it must still name /login: {NOTHING_TO_ASK}"
    );
    assert!(
        NOTHING_TO_ASK.contains("installed coding agent"),
        "it must name the agent route /login offers: {NOTHING_TO_ASK}"
    );
    assert!(
        !NOTHING_TO_ASK.contains("/model"),
        "no login route here leaves a model to choose: {NOTHING_TO_ASK}"
    );
}

/// The built-in providers, as one generation the tests read against.
fn catalogue() -> Providers {
    providers()
        .expect("the built-in providers register")
        .snapshot()
}

/// Every record the registry holds, in the order it holds them.
fn every() -> Vec<Served> {
    offered(&catalogue()).collect()
}

/// The first of them, which is the one a fresh build opens the panels on.
fn first() -> Served {
    every().first().copied().expect("a provider is registered")
}

/// The record `run` resolves before it asks for a model.
fn serving(named: &str) -> Served {
    served(&catalogue(), named).expect("a provider this build has")
}

/// The credential sources a test resolves a provider against.
fn authenticating<'a>(
    settings: &'a Settings,
    from: &'a dyn Fn(&str) -> Option<String>,
    stored: &'a StoredCredentials,
    subscriptions: &'a Subscriptions,
) -> startup::ProviderAuth<'a> {
    startup::ProviderAuth {
        settings,
        from,
        stored,
        subscriptions,
    }
}

/// A machine holding these variables and no others.
fn holding<'a>(set: &'a [&'a str]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| set.contains(&name).then(|| "a-key".to_owned())
}

/// The same, for a machine where what a variable holds is the point.
///
/// A name and a value rather than a name, because a variable exported blank is
/// set and holds no key, and which of those two facts wins is what the tests
/// below are about.
fn exported<'a>(set: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        set.iter()
            .find(|(exported, _)| *exported == name)
            .map(|(_, value)| (*value).to_owned())
    }
}

/// Which provider a flagless run lands on, on a machine nobody has logged in
/// from. The store is the other half of the same question and has its own
/// helper below; every test that is about a variable is asking this one.
fn lands(
    settings: &Settings,
    from: &dyn Fn(&str) -> Option<String>,
) -> Result<Option<Served>, AppError> {
    landing(settings, from, &StoredCredentials::default())
}

/// The same, on a machine that has.
fn landing(
    settings: &Settings,
    from: &dyn Fn(&str) -> Option<String>,
    keys: &StoredCredentials,
) -> Result<Option<Served>, AppError> {
    chosen(
        &catalogue(),
        authenticating(
            settings,
            from,
            keys,
            &Subscriptions::production(&crucible_auth::Renewals::new()),
        ),
    )
}

#[test]
fn a_key_written_down_sets_a_provider_up_with_no_variable_exported() {
    // The whole point of `/login`: a key given once and a shell that says
    // nothing about it ever again.
    let sample = Sample::new("stored-only");
    let keys = sample.stored("openai");

    let found = landing(&Settings::default(), &holding(&[]), &keys).expect("one key, written down");

    assert_eq!(found.map(|found| found.name), Some("openai"));
}

#[test]
fn a_subscription_written_down_sets_up_its_provider_too() {
    // A stored account login is a credential the same way an exported key is:
    // a machine whose only authentication is a subscription still opens on its
    // provider rather than being told nothing is set up.
    let sample = Sample::new("subscription-only");
    let keys = sample.subscribed("openai");

    let found = landing(&Settings::default(), &holding(&[]), &keys)
        .expect("one subscription, no ambiguity");

    assert_eq!(found.map(|found| found.name), Some("openai"));
}

#[test]
fn a_subscription_is_available_only_to_a_registered_account_route() {
    let sample = Sample::new("unsupported-subscription");
    let stored = sample.subscribed("anthropic");

    let found = landing(&Settings::default(), &holding(&[]), &stored)
        .expect("an unsupported stored shape is not a credential");

    assert!(found.is_none());
}

#[test]
fn a_subscription_does_not_authenticate_a_custom_api_key_audience() {
    let sample = Sample::new("subscription-custom-audience");
    let stored = sample.subscribed("openai");
    let settings =
        sample.user(r#"{"providers":{"openai":{"baseUrl":"https://gateway.example/v1"}}}"#);

    let found = landing(&settings, &holding(&[]), &stored)
        .expect("an account token is not sent to a custom address");

    assert!(found.is_none());
}

#[test]
fn kimi_product_names_keep_their_wire_identifiers_and_effort_sets() {
    let moonshot = serving("moonshot");
    let offered: Vec<_> = moonshot
        .models
        .iter()
        .map(|model| (model.name, model.shown, model.rungs))
        .collect();

    assert_eq!(
        offered,
        [
            ("k3.1-pro", "K3.1 Pro", KIMI),
            ("k3.1-pro-highspeed", "K3.1 Pro Highspeed", KIMI),
            ("k3", "K3", KIMI),
            ("k3-256k", "K3-256k", KIMI),
            ("kimi-for-coding", "K2.8 Preview", KIMI),
            ("kimi-for-coding-highspeed", "K2.7 Coding Highspeed", KIMI),
        ]
    );
    for model in [
        "k3.1-pro",
        "k3.1-pro-highspeed",
        "k3",
        "k3-256k",
        "kimi-for-coding",
        "kimi-for-coding-highspeed",
    ] {
        assert_eq!(
            rungs(&catalogue(), "moonshot", model),
            [Effort::Low, Effort::High, Effort::Max]
        );
    }
}

#[test]
fn deepseek_rows_show_the_version_its_pricing_page_names() {
    // `deepseek-flash` names no version, and the model behind it changes
    // when DeepSeek upgrades it, so the row says which one it is now, spelled
    // the way the wire spells its names. The wire name stays what DeepSeek's
    // API takes.
    let deepseek = serving("deepseek");
    let offered: Vec<_> = deepseek
        .models
        .iter()
        .map(|model| (model.name, model.shown))
        .collect();

    assert_eq!(
        offered,
        [
            ("deepseek-flash", "deepseek-v4.1-flash-1017"),
            ("deepseek-v4-pro", "deepseek-v4-pro-0813"),
        ]
    );
    // What a client is told a usage group is called.
    assert_eq!(
        model_shown("deepseek", "deepseek-flash"),
        Some("deepseek-v4.1-flash-1017")
    );
    assert_eq!(
        model_shown("deepseek", "deepseek-v4-pro"),
        Some("deepseek-v4-pro-0813")
    );
}

/// The OpenAI models offered with no price on the published API, each beside
/// why: one OpenAI's own pages do not price. Every other offered model must be
/// priced.
const UNPRICED_OPENAI: &[(&str, &str)] = &[];

#[test]
fn every_offered_openai_model_is_priced_or_says_why_not() {
    // The offer list and the price records are written in different crates,
    // and a model offered with no record runs while `/usage` reads `not
    // priced`. It is asked on the newest day a record was read, so a record
    // reviewed since an older day is never read as missing.
    let openai = serving("openai");
    let provider = built(openai, &Settings::default());
    let unpriced: Vec<&str> = openai
        .models
        .iter()
        .map(|model| model.name)
        .filter(|&name| {
            let record = provider.prompt_cache_capabilities(name);
            provider
                .prompt_cache_pricing(
                    name,
                    record.model_revision(),
                    Some(64_000),
                    crucible_models::PromptCachePricedRetention::NotSelected(
                        PromptCacheRetentionClass::ProviderDefault,
                    ),
                    OpenAi::prices_reviewed(),
                )
                .expect("a compiled record is never ambiguous")
                .is_none()
        })
        .collect();
    let excused: Vec<&str> = UNPRICED_OPENAI.iter().map(|&(name, _)| name).collect();

    assert_eq!(
        unpriced, excused,
        "offered with no price on the published API on the newest day in \
         `PRICES_REVIEWED`: give the model a record in force on that day, or list \
         it in `UNPRICED_OPENAI` with why"
    );
}

#[test]
fn a_provider_holding_a_key_both_ways_is_one_provider_rather_than_two() {
    // Somebody who logged in and then exported the same key — which is what
    // happens the first time they put it in a shell profile. Counted twice it
    // is two providers to the question of which to ask, and the run they were
    // trying to set up ends by asking them to choose between openai and openai.
    let sample = Sample::new("stored-and-exported");
    let keys = sample.stored("openai");

    let found = landing(&Settings::default(), &holding(&["OPENAI_API_KEY"]), &keys)
        .expect("one provider, held twice");

    assert_eq!(found.map(|found| found.name), Some("openai"));
}

#[test]
fn a_provider_whose_access_names_an_agent_is_reachable_with_no_credential_of_its_own() {
    // The agent signs in for itself, so a provider it runs for holds nothing
    // crucible could read, and is reached all the same: named in the
    // configuration it is the one asked, and alone it is the one there is.
    let agent = r#""providers": {"anthropic": {"access": {"type": "externalAgent", "instance": "mine"}}},
        "externalAgents": {"mine": {"driver": "claude", "executable": "claude"}}"#;
    for (at, document) in [
        format!(r#"{{"provider": "anthropic", {agent}}}"#),
        format!("{{{agent}}}"),
    ]
    .into_iter()
    .enumerate()
    {
        let sample = Sample::new(&format!("agent-chosen-{at}"));
        let settings = sample.user(&document);

        let found = landing(&settings, &holding(&[]), &StoredCredentials::default())
            .expect("a provider an agent runs for");

        assert_eq!(
            found.map(|found| found.name),
            Some("anthropic"),
            "{document}"
        );
    }
}

#[test]
fn a_stored_key_and_an_exported_key_leave_the_provider_for_model_to_choose() {
    let sample = Sample::new("stored-ambiguous");
    let keys = sample.stored("openai");

    let found = landing(
        &Settings::default(),
        &holding(&["ANTHROPIC_API_KEY"]),
        &keys,
    )
    .expect("several credentials are not a startup failure");

    assert!(found.is_none());
}

#[test]
fn the_source_a_credential_came_from_is_the_one_construction_would_use() {
    // `/logout` names what remains after a removal from this answer, so it has
    // to be the same order `startup::provider` resolves in: a deliberate
    // account login, then the inherited variable, then the stored key.
    let subscriptions = Subscriptions::production(&crucible_auth::Renewals::new());

    let sample = Sample::new("source-subscription");
    let stored = sample.subscribed("openai");
    let source = credential_source(
        serving("openai"),
        authenticating(
            &Settings::default(),
            &holding(&["OPENAI_API_KEY"]),
            &stored,
            &subscriptions,
        ),
    );
    assert_eq!(source, Some(CredentialSource::Subscription));

    let source = credential_source(
        serving("anthropic"),
        authenticating(
            &Settings::default(),
            &holding(&["ANTHROPIC_API_KEY"]),
            &StoredCredentials::default(),
            &subscriptions,
        ),
    );
    assert_eq!(
        source,
        Some(CredentialSource::Environment("ANTHROPIC_API_KEY".into()))
    );

    let sample = Sample::new("source-stored");
    let stored = sample.stored("openai");
    let source = credential_source(
        serving("openai"),
        authenticating(&Settings::default(), &holding(&[]), &stored, &subscriptions),
    );
    assert_eq!(source, Some(CredentialSource::StoredKey));

    // A plan's token is the vendor's: pointed at a configured gateway, the
    // subscription is no source at all.
    let settings =
        sample.user(r#"{"providers": {"openai": {"baseUrl": "https://gateway.example/v1"}}}"#);
    let stored = sample.subscribed("openai");
    let source = credential_source(
        serving("openai"),
        authenticating(&settings, &holding(&[]), &stored, &subscriptions),
    );
    assert_eq!(source, None);
}

#[test]
fn a_run_that_named_no_provider_goes_to_the_one_whose_key_is_set() {
    // The defect: `crucible` on a machine holding only OPENAI_API_KEY opened on
    // an Anthropic model, so the provider the session ran against was the one
    // there was nothing to authenticate with.
    for one in every() {
        let found = lands(&Settings::default(), &holding(&[one.key])).expect("one key, no doubt");

        assert_eq!(found.map(|found| found.name), Some(one.name), "{}", one.key);
    }
}

#[test]
fn a_machine_holding_no_key_at_all_has_no_provider() {
    // Not a fallback and not a refusal to start: there is nothing to ask, and
    // the session opens saying so with the prompt still there to set one up
    // from.
    assert!(
        lands(&Settings::default(), &holding(&[]))
            .expect("no key is not an error")
            .is_none()
    );
}

#[test]
fn a_machine_holding_every_key_starts_with_the_provider_open() {
    // Authentication makes every row reachable; it does not pick one by
    // declaration order. `/model` is the interactive place that chooses both
    // halves, and a launch that refuses to start would strand a machine one
    // command away from that choice.
    let keys: Vec<&str> = every().iter().map(|one| one.key).collect();
    let found = lands(&Settings::default(), &holding(&keys)).expect("several keys are usable");

    assert!(found.is_none());
}

#[test]
fn a_machine_holding_every_key_asks_the_provider_it_was_told_to() {
    // The one setting that chooses a vendor, and the whole of what settles a
    // machine set up for two.
    let sample = Sample::new("provider-decides");
    let settings = sample.user(r#"{"provider": "openai"}"#);
    let keys: Vec<&str> = every().iter().map(|one| one.key).collect();

    let found = lands(&settings, &holding(&keys)).expect("the file chose");

    assert_eq!(found.map(|found| found.name), Some("openai"));
}

#[test]
fn an_unavailable_configured_provider_does_not_replace_itself_with_another() {
    // A remembered choice cannot authenticate itself. Falling through to the
    // other key would send a turn to a provider nobody chose; retaining the
    // unavailable choice would make a normal launch fail before `/login` can
    // repair it. The run therefore opens with no provider selected.
    let sample = Sample::new("named-over-keyed");
    let settings = sample.user(r#"{"provider": "anthropic"}"#);

    let found = lands(&settings, &holding(&["OPENAI_API_KEY"])).expect("the file chose");

    assert!(found.is_none());
}

#[test]
fn a_model_written_under_a_provider_never_chooses_that_provider() {
    // The failure this key was added for. `providers.openai.model` says what to
    // ask openai for, and it used to be read as saying to ask openai — so a
    // machine holding two keys was sent to whichever vendor a model had been
    // picked for weeks earlier, with nothing on screen saying so.
    let sample = Sample::new("model-is-not-a-provider");
    let settings = sample.settings(r#"{"providers": {"openai": {"model": "gpt-5.6"}}}"#);
    let keys: Vec<&str> = every().iter().map(|one| one.key).collect();

    assert!(
        lands(&settings, &holding(&keys)).unwrap().is_none(),
        "a model is what to ask a provider for, not which provider to ask"
    );
}

#[test]
fn a_provider_this_build_does_not_serve_is_refused_before_anything_is_drawn() {
    // Written by hand, or written by a later crucible and read back by this
    // one. Either way it is the same sentence the flag gets, naming what this
    // build has — and not a silent fall through to whichever key is exported.
    let sample = Sample::new("named-nobody");
    let settings = sample.user(r#"{"provider": "gemini"}"#);

    let problem = lands(&settings, &holding(&["OPENAI_API_KEY"])).expect_err("no such provider");

    assert!(problem.to_string().contains("gemini"), "{problem}");
}

#[test]
fn every_variable_a_key_is_read_from_is_named_the_usual_one_included() {
    // Naming another variable moves where anthropic's key is read from. The usual name can
    // still hold one exported before the setting was written, so both are
    // named, and every other provider keeps its own.
    let sample = Sample::new("key-variables");
    let settings = sample.user(&format!(
        r#"{{"providers": {{"anthropic": {{{}}}}}}}"#,
        crate::access::naming("WORK_ANTHROPIC_KEY")
    ));
    let providers = catalogue();

    let named: Vec<&str> = key_variables(&providers, &settings).collect();

    for one in every() {
        assert!(
            named.contains(&one.key),
            "{} is missing from {named:?}",
            one.key
        );
    }
    assert!(named.contains(&"WORK_ANTHROPIC_KEY"), "{named:?}");
}

#[test]
fn a_variable_exported_blank_holds_no_key() {
    // The shell it happens in: `ANTHROPIC_API_KEY=` is how a machine turns that
    // provider off, and it used to count as a key held. Both ways round, so
    // nothing is being tilted towards either provider, and every spelling of
    // blank.
    for blank in ["", " ", "\n"] {
        for one in every() {
            let machine: Vec<(&str, &str)> = every()
                .iter()
                .map(|other| {
                    (
                        other.key,
                        if other.name == one.name {
                            "a-key"
                        } else {
                            blank
                        },
                    )
                })
                .collect();

            let found = lands(&Settings::default(), &exported(&machine)).expect("one real key");

            assert_eq!(
                found.map(|found| found.name),
                Some(one.name),
                "{} against {blank:?}",
                one.key
            );
        }
    }
}

#[test]
fn a_machine_whose_every_variable_is_blank_has_nothing_set_up() {
    let machine: Vec<(&str, &str)> = every().iter().map(|one| (one.key, "")).collect();

    assert!(
        lands(&Settings::default(), &exported(&machine))
            .expect("blank is not a key")
            .is_none()
    );
}

#[test]
fn the_variable_a_key_is_looked_for_in_is_the_one_the_configuration_names() {
    // A key kept under another name is still that provider's key. Reading only
    // the vendor's usual name would miss it and leave the machine looking as
    // though nothing were set up.
    let sample = Sample::new("keyed-variable");
    let settings = sample.user(&format!(
        r#"{{"providers": {{"openai": {{{}}}}}}}"#,
        crate::access::naming("WORK_OPENAI_KEY")
    ));

    let found = lands(&settings, &holding(&["WORK_OPENAI_KEY"])).expect("one key");

    assert_eq!(found.map(|found| found.name), Some("openai"));
}

#[test]
fn a_display_name_is_the_typed_name_under_the_vendor_s_own_capitals() {
    // Two spellings of one provider, and only one of them is ever matched
    // against — so the one nobody types is the one free to drift. A panel
    // offering `OpenAl` writes its key down under `openai` and reads correctly
    // to everybody except the person deciding which vendor they are logging in
    // to.
    // Letters only: `Z.ai` is typed `zai`, and the dot is the vendor's.
    for one in every() {
        let letters: String = one
            .shown
            .chars()
            .filter(char::is_ascii_alphanumeric)
            .collect();
        assert!(
            letters.to_lowercase().starts_with(one.name),
            "{} is offered as {}",
            one.name,
            one.shown
        );
    }
}

#[test]
fn every_provider_offers_a_few_models_and_never_a_list_to_scroll() {
    // The panel is a list to look down, not a catalogue. Fifteen is room for
    // a vendor's current generation and the one before it, which is what a
    // migration needs on screen at once; past that a list stops being read
    // and starts being searched. A name that is not on it is still typed,
    // which is what keeps the ceiling a ceiling rather than a claim about
    // what the vendor serves.
    for one in every() {
        assert!(!one.models.is_empty(), "{}", one.name);
        assert!(one.models.len() <= 15, "{}: {}", one.name, one.models.len());
    }
}

#[test]
fn requested_models_have_exact_limits_and_supported_effort_ladders() {
    for (provider, model, window, output) in [
        ("google", "gemini-4-carbon", 1_048_576, 32_768),
        ("google", "gemini-4-neon", 1_048_576, 65_536),
        ("google", "gemini-4-hydrogen", 1_048_576, 65_536),
        ("google", "gemini-3.8-flash", 1_048_576, 65_536),
        ("google", "gemini-3.6-flash", 1_048_576, 65_536),
        ("google", "gemini-3.1-pro-preview", 1_048_576, 65_536),
        ("anthropic", "claude-fable-5-2", 1_000_000, 128_000),
        ("anthropic", "claude-fable-5-1", 1_000_000, 128_000),
        ("anthropic", "claude-haiku-5-5", 1_000_000, 128_000),
        ("openai", "gpt-6.2-astra", 922_000, 128_000),
        ("openai", "gpt-6.2-sol", 922_000, 128_000),
        ("openai", "gpt-6-astra", 922_000, 128_000),
        ("openai", "gpt-6.1-terra", 922_000, 128_000),
        ("meta", "muse-wonder-1.0", 1_048_576, 131_072),
        ("meta", "muse-ember-1.0", 1_048_576, 524_288),
        ("minimax", "MiniMax-M4", 1_000_000, 262_144),
        ("minimax", "MiniMax-M3.1-Flash", 1_000_000, 524_288),
    ] {
        let served = serving(provider);
        assert!(
            served.models.iter().any(|offered| offered.name == model),
            "missing offer {provider}/{model}"
        );
        let facts = facts(provider, model).expect("reviewed model facts");
        assert_eq!((facts.window, facts.output), (window, output));
        let expected = if matches!(model, "gemini-4-neon" | "gemini-4-hydrogen") {
            &[Effort::Low, Effort::Medium, Effort::High, Effort::Xhigh][..]
        } else if provider == "google" {
            &[Effort::Low, Effort::Medium, Effort::High][..]
        } else {
            &Effort::LADDER[..]
        };
        assert_eq!(rungs(&catalogue(), provider, model), expected);
    }
    assert_eq!(serving("google").key, "GEMINI_API_KEY");
    // The database's output for `MiniMax-M3`; the vendor's pages state none.
    let m3 = facts("minimax", "MiniMax-M3").expect("reviewed model facts");
    assert_eq!((m3.window, m3.output), (1_000_000, 524_288));
    // `qwen4-max` answers in up to 262,144 tokens with thinking on, which it
    // always is here; its rungs are held with the other Qwen models'.
    let qwen = facts("qwen", "qwen4-max").expect("reviewed model facts");
    assert_eq!((qwen.window, qwen.output), (1_000_000, 262_144));
}

#[test]
fn google_key_discovery_preserves_empty_custom_stored_and_ambiguous_choices() {
    let defaults = Settings::default();
    assert_eq!(
        lands(&defaults, &holding(&["GEMINI_API_KEY"]))
            .unwrap()
            .map(|one| one.name),
        Some("google")
    );
    assert!(
        lands(&defaults, &exported(&[("GEMINI_API_KEY", " \t")]))
            .unwrap()
            .is_none()
    );
    assert!(
        lands(&defaults, &holding(&["GEMINI_API_KEY", "OPENAI_API_KEY"]))
            .unwrap()
            .is_none()
    );
    let sample = Sample::new("google-key-discovery");
    let custom = sample.user(&format!(
        r#"{{"providers":{{"google":{{{}}}}}}}"#,
        crate::access::naming("WORK_GEMINI")
    ));
    assert!(
        lands(&custom, &holding(&["GEMINI_API_KEY"]))
            .unwrap()
            .is_none()
    );
    assert_eq!(
        lands(&custom, &holding(&["WORK_GEMINI"]))
            .unwrap()
            .map(|one| one.name),
        Some("google")
    );
    let stored = sample.stored("google");
    assert_eq!(
        landing(&defaults, &holding(&[]), &stored)
            .unwrap()
            .map(|one| one.name),
        Some("google")
    );
    assert_eq!(
        landing(&defaults, &holding(&["GEMINI_API_KEY"]), &stored)
            .unwrap()
            .map(|one| one.name),
        Some("google")
    );
    assert!(
        landing(&defaults, &holding(&["ANTHROPIC_API_KEY"]), &stored)
            .unwrap()
            .is_none()
    );
    let subscriptions = Subscriptions::production(&crucible_auth::Renewals::new());
    assert_eq!(
        credential_source(
            serving("google"),
            authenticating(
                &defaults,
                &holding(&["GEMINI_API_KEY"]),
                &stored,
                &subscriptions
            )
        ),
        Some(CredentialSource::Environment("GEMINI_API_KEY".into()))
    );
}

#[test]
fn google_never_uses_a_stored_product_subscription_as_api_authority() {
    let subscriptions = Subscriptions::production(&crucible_auth::Renewals::new());
    assert!(!subscriptions.supports("google"));
    assert!(subscriptions.routes("google").is_empty());
    assert!(
        subscriptions
            .accounts()
            .iter()
            .all(|account| account.provider() != "google")
    );
    let sample = Sample::new("google-subscription-is-not-api-authority");
    let stored = sample.subscribed("google");
    let defaults = Settings::default();
    assert!(
        landing(&defaults, &holding(&[]), &stored)
            .unwrap()
            .is_none()
    );
    let from = holding(&[]);
    let auth = authenticating(&defaults, &from, &stored, &subscriptions);
    let http = HttpTurns::unavailable();
    assert!(startup::provider(Some(serving("google")), NOTHING_TO_ASK, auth, &http).is_err());
}

#[test]
fn every_model_serves_its_rungs_weakest_first_and_names_none_of_them_twice() {
    // The ladder is drawn between two ends — faster on the left, smarter on the
    // right — and those ends are a claim about the order of what is between
    // them. A set written down out of order draws a track whose ends are wrong,
    // which is worse than a missing rung: nothing on screen says so.
    for one in every() {
        for model in one.models {
            let ladder: Vec<usize> = model
                .rungs
                .iter()
                .map(|rung| {
                    Effort::LADDER
                        .iter()
                        .position(|known| known == rung)
                        .expect("a rung of the ladder")
                })
                .collect();

            // Strictly, which is what makes this the uniqueness check as well:
            // a rung written down twice is a rung that stands still under an
            // arrow key.
            assert!(
                ladder.is_sorted_by(|here, next| here < next),
                "{}: {:?}",
                model.name,
                model.rungs
            );
        }
    }
}

#[test]
fn a_model_nobody_wrote_down_is_offered_every_rung_rather_than_none() {
    // The table is read off somebody else's documentation and goes stale
    // between releases. What is not in it is not a model that serves nothing —
    // it is a model this build knows nothing about, and the choice is between
    // offering a rung its vendor may refuse and withholding one it serves. The
    // first is a sentence back from the vendor; the second is crucible deciding
    // what a model it has never heard of can do.
    assert_eq!(
        rungs(&catalogue(), "anthropic", "claude-opus-9"),
        Effort::LADDER
    );

    // Including under a provider this build does not serve, which is the same
    // ignorance arrived at from the other side.
    assert_eq!(rungs(&catalogue(), "ollama", "llama-4"), Effort::LADDER);

    // And a name is only known under the provider it was written down for: two
    // vendors serving one name serve it on their own terms.
    assert_eq!(
        rungs(&catalogue(), "openai", "claude-haiku-4-5"),
        Effort::LADDER
    );
    assert!(rungs(&catalogue(), "anthropic", "claude-haiku-4-5").is_empty());
}

/// Every model crucible offers, and what the generated table says it reads.
///
/// Named by provider rather than one by one: a model added to `OFFERED` later
/// is covered by these the moment the table is regenerated, which is the point
/// at which somebody is reading the diff anyway.
fn accepting(one: Modality) -> Vec<&'static str> {
    models::FACTS
        .iter()
        .filter(|facts| facts.accepts.contains(one))
        .map(|facts| facts.provider)
        .collect()
}

#[test]
fn the_models_table_has_a_row_for_every_model_crucible_offers_and_no_others() {
    // What is checked in cannot be reproduced here: the database it was read
    // from is served over the network and this repository keeps no copy, so no
    // test can say the numbers are right. This says the shape is, which is the
    // half that goes wrong by hand — a model added to the catalogue and never
    // read from the database is one crucible offers and knows no window for,
    // and a row left behind by a model that was withdrawn is a limit nothing
    // will ever be held to.
    let offered: Vec<(&str, &str)> = every()
        .iter()
        .flat_map(|one| one.models.iter().map(move |model| (one.name, model.name)))
        .collect();

    for (provider, model) in &offered {
        assert!(
            facts(provider, model).is_some(),
            "{provider}/{model} is offered and has no row — run generate-models"
        );
    }

    for row in models::FACTS {
        assert!(
            offered.contains(&(row.provider, row.model)),
            "{}/{} has a row and is offered by nobody",
            row.provider,
            row.model
        );
    }
}

#[test]
fn the_models_table_says_every_model_reads_text_and_all_but_three_read_an_image() {
    assert!(
        !models::FACTS.is_empty(),
        "the table is generated and is never empty"
    );
    for facts in models::FACTS {
        let named = facts.model;
        assert!(facts.accepts.contains(Modality::Text), "{named} reads text");
        // These three read text alone, as their vendors' pages say.
        let text_alone = matches!(named, "deepseek-v4-pro" | "glm-5.3" | "glm-5.2");
        assert_eq!(
            facts.accepts.contains(Modality::Image),
            !text_alone,
            "{named} reads an image"
        );
    }
}

#[test]
fn the_models_table_gives_a_pdf_to_the_models_whose_vendors_read_one() {
    for facts in models::FACTS {
        let expected = matches!(
            facts.provider,
            "anthropic" | "google" | "meta" | "openai" | "xai"
        ) || matches!(
            facts.model,
            "glm-5.4" | "glm-5.3-flash" | "mistral-large-4" | "qwen4-max" | "qwen3.8-max"
        );
        assert_eq!(
            facts.accepts.contains(Modality::Pdf),
            expected,
            "{} reading a PDF",
            facts.model,
        );
    }
    assert!(accepting(Modality::Pdf).contains(&"anthropic"));
}

#[test]
fn the_models_table_gives_video_and_audio_to_the_models_whose_vendors_read_them() {
    for facts in models::FACTS {
        let video = matches!(
            facts.provider,
            "moonshot" | "google" | "meta" | "mimo" | "qwen"
        ) || matches!(
            facts.model,
            "glm-5.4" | "glm-5.3-flash" | "MiniMax-M3" | "MiniMax-M3.1-Flash"
        );
        assert_eq!(
            facts.accepts.contains(Modality::Video),
            video,
            "{} reading a video",
            facts.model,
        );
        assert_eq!(
            facts.accepts.contains(Modality::Audio),
            matches!(facts.provider, "google" | "meta" | "mimo"),
            "{} audio support",
            facts.model,
        );
    }
    let mut audio = accepting(Modality::Audio);
    audio.sort_unstable();
    audio.dedup();
    assert_eq!(audio, ["google", "meta", "mimo"]);
}

#[test]
fn the_registry_holds_every_built_in_provider_as_a_built_in_source() {
    // What a provider from somewhere else will be read beside. A row whose
    // provenance said anything but "built in" would be one this build compiled
    // in and then reported as somebody else's.
    let providers = catalogue();

    for one in providers.entries() {
        assert_eq!(
            one.provenance().id(),
            format!("crucible:{}", one.id()),
            "{}",
            one.id()
        );
        assert_eq!(one.provenance().kind(), SourceKind::Builtin, "{}", one.id());
    }

    assert_eq!(
        providers.entries().len(),
        every().len(),
        "every built-in record is registered exactly once"
    );
}

#[test]
fn two_records_answering_to_one_name_are_refused_and_both_sources_are_named() {
    // A provider is named on a flag, in a file and on a panel. Two arms under
    // one name is a key sent to whichever of them registered last, decided by
    // load order and visible nowhere — so the second one is refused instead.
    let registry = providers().expect("the built-in providers register");
    let mut staged = registry.stage();
    let again = Arm::builtin(serving("anthropic")).expect("a record of the same name");

    let problem = staged
        .register(again)
        .expect_err("a second arm under a registered name");

    let said = problem.to_string();
    assert!(said.contains("anthropic"), "{said}");
    assert!(
        said.contains("crucible:anthropic"),
        "{said} names neither source"
    );
}

#[test]
fn the_names_a_refusal_offers_are_the_ones_the_registry_holds_now() {
    // The sentence is built from the generation in force rather than from the
    // list this build was compiled with, so a provider registered later is one
    // a mistyped name is told about.
    let providers = catalogue();
    let said = names(&providers);

    assert_eq!(
        said,
        every()
            .iter()
            .map(|one| one.name)
            .collect::<Vec<_>>()
            .join(", ")
    );
}

#[test]
fn a_provider_built_from_its_record_is_the_one_the_vendor_module_makes() {
    // The registry moved which arm builds a provider; it did not move what the
    // arm builds. Prompt caching is the fact a session's spend is decided by,
    // and it is read off the provider object rather than off the name, so a
    // record wired to the wrong factory would be silently cheap or silently
    // expensive rather than wrong on screen.
    let stored = StoredCredentials::default();
    let subscriptions = Subscriptions::production(&crucible_auth::Renewals::new());
    let settings = Settings::default();
    let from = holding(&["ANTHROPIC_API_KEY"]);
    let http = HttpTurns::unavailable();

    let built = startup::provider(
        Some(serving("anthropic")),
        NOTHING_TO_ASK,
        authenticating(&settings, &from, &stored, &subscriptions),
        &http,
    )
    .expect("a key is exported for it");

    let direct = crucible_provider::Anthropic::at(
        crucible_provider::Anthropic::VENDOR,
        Box::new(crucible_credentials::HeaderKey::new(
            crucible_credentials::ApiKey::from_lookup("ANTHROPIC_API_KEY", &from).expect("the key"),
            crucible_credentials::Header::bare("x-api-key"),
        )),
        Box::new(HttpTurns::unavailable()),
    );

    assert_eq!(built.name(), direct.name());
    assert_eq!(
        built.prompt_cache_capabilities("claude-opus-5"),
        direct.prompt_cache_capabilities("claude-opus-5"),
        "the record builds the vendor's own arm"
    );
}

/// Anthropic's record with a different offer list under it.
///
/// The offer list and the generated table are written by different hands, and
/// what these tests are about is what happens where the two disagree — so the
/// list is the half that moves.
fn offering(models: &'static [Model]) -> Served {
    Served {
        models,
        ..serving("anthropic")
    }
}

#[test]
fn a_models_record_is_the_offer_list_and_the_generated_table_joined() {
    // The two halves a limit is read from used to be read separately: the rungs
    // off the offer list, the window and the ceiling off the table. One record
    // holding both is what lets a reader ask once, and what lets a provider
    // registered at run time answer the same question without a row here.
    let providers = catalogue();
    let described =
        capabilities(&providers, "anthropic", "claude-opus-5").expect("a model this build offers");

    assert_eq!(described.name(), "claude-opus-5");
    assert_eq!(described.window(), 1_000_000, "the table's half");
    assert_eq!(described.output(), 128_000, "the table's half");
    assert!(
        described.accepts().contains(Modality::Pdf),
        "the table's half"
    );

    let offered = serving("anthropic")
        .models
        .iter()
        .find(|model| model.name == "claude-opus-5")
        .expect("the offer list names it");
    assert_eq!(described.rungs(), offered.rungs, "the offer list's half");
    assert_eq!(described.shown(), offered.shown, "the offer list's half");
}

#[test]
fn a_model_no_arm_offers_is_nothing_known_rather_than_a_record_of_zeroes() {
    // A name one word from an offered one, and a provider nobody registered.
    // Both answer nothing, which is what leaves the caller free to fall back to
    // a configured figure — where a record of zeroes would be a session that
    // threw itself away on the first turn.
    let providers = catalogue();

    assert!(capabilities(&providers, "anthropic", "claude-opus-9").is_none());
    assert!(capabilities(&providers, "nobody", "claude-opus-5").is_none());
}

#[test]
fn a_model_offered_with_no_row_in_the_table_stops_the_run() {
    // The offer list is written by hand and the table is generated, so a model
    // added to one and never read into the other is the way these two come
    // apart. Caught where the arm is built, because the alternative is a name
    // on the panel that answers "nothing known" to every question about it.
    const UNLISTED: &[Model] = &[Model::new("claude-from-the-future", &[])];

    let refused = Arm::builtin(offering(UNLISTED)).expect_err("a model with no row");

    let said = refused.to_string();
    assert!(said.contains("claude-from-the-future"), "{said}");
    assert!(said.contains("generate-models"), "{said}");
}

#[test]
fn an_offer_list_that_describes_a_model_wrongly_stops_the_run() {
    // The rungs travel with the offer list, and the panel draws them faster on
    // the left and smarter on the right. A set written down backwards draws a
    // track whose ends are wrong and says so nowhere, so the arm refuses to
    // hold the record rather than the panel refusing to draw it.
    const BACKWARDS: &[Model] = &[Model::new("claude-opus-5", &[Effort::Max, Effort::Low])];

    let refused = Arm::builtin(offering(BACKWARDS)).expect_err("a backwards ladder");

    let said = refused.to_string();
    assert!(said.contains("claude-opus-5"), "{said}");
    assert!(said.contains("max, low"), "{said}");
}

/// The provider one built-in record builds, with a key exported for it.
///
/// The arm's own factory rather than the vendor module's constructor: what
/// these tests are about is what survives the trip through the registry, so
/// the trip has to be taken.
fn built(serving: Served, settings: &Settings) -> Box<dyn Provider> {
    let stored = StoredCredentials::default();
    let subscriptions = Subscriptions::production(&crucible_auth::Renewals::new());
    let key = [serving.key];
    let from = holding(&key);
    let http = HttpTurns::unavailable();

    startup::provider(
        Some(serving),
        NOTHING_TO_ASK,
        authenticating(settings, &from, &stored, &subscriptions),
        &http,
    )
    .expect("a key is exported for it")
}

#[test]
fn every_offered_models_fast_form_is_the_one_its_provider_answers() {
    // The list is read before any provider is set up, and the provider answers
    // for itself once it is: two sources of one fact, held to one answer here.
    let settings = Settings::default();
    let mut switched = 0;

    for serving in every() {
        let provider = built(serving, &settings);
        for model in serving.models {
            let listed = (serving.fast)(model.name);
            assert_eq!(
                listed,
                provider.fast(model.name),
                "{}/{}",
                serving.name,
                model.name
            );
            switched += usize::from(listed.switched());
        }
    }
    assert!(switched > 0, "no offered model has a fast form to compare");
}

#[test]
fn every_offered_model_keeps_its_own_reviewed_cache_record_through_the_registry() {
    // The offer list and the reviewed cache records are written in different
    // files by different hands, and a model in one and not the other is silent:
    // the run works, the caching stops, and the bill is the only place it
    // shows. Asserting each record names the model it was asked about is what
    // makes a provider-wide answer — one arm, one booleanish record for every
    // model under it — fail here rather than in a month's usage. The revision
    // is the vendor's own, which is dated where the wire name is not, so it is
    // required to begin with the name asked about rather than to equal it.
    let settings = Settings::default();

    for serving in every() {
        let provider = built(serving, &settings);

        for model in serving.models {
            let record = provider.prompt_cache_capabilities(model.name);

            assert_eq!(
                record.support(),
                PromptCacheSupport::Supported,
                "{}/{} is offered with no reviewed cache record",
                serving.name,
                model.name
            );
            let revision = record
                .model_revision()
                .expect("a supported record names the revision it was reviewed against");
            assert!(
                revision.starts_with(model.name),
                "{}/{} answers with {revision}, which is another model's revision",
                serving.name,
                model.name
            );
            assert!(
                !record.mechanisms().is_empty(),
                "{}/{} claims support with no mechanism",
                serving.name,
                model.name
            );
            let provenance = record
                .provenance()
                .expect("a supported record names the documentation it was read from");
            assert_eq!(
                record.record_version(),
                provenance.record_version(),
                "{}/{} was re-reviewed on one side and not the other",
                serving.name,
                model.name
            );
            assert!(
                !provenance.source_url().is_empty() && !provenance.reviewed_on().is_empty(),
                "{}/{} names no documentation and no date",
                serving.name,
                model.name
            );

            // The threshold and the content it applies to are the two figures
            // a mechanism is useless without. A mechanism kept and its figures
            // dropped is the same collapse one level down: support survives
            // the migration and what to send with it does not. The retentions
            // are deliberately not asserted here — every constructor supplies
            // a non-empty default, so a check on them could not go red and
            // would say nothing about what it covered.
            for mechanism in record.mechanisms() {
                assert!(
                    mechanism.minimum_prefix_tokens() > 0,
                    "{}/{} offers {} with no threshold",
                    serving.name,
                    model.name,
                    mechanism.mechanism().as_str()
                );
                assert!(
                    !mechanism.content().is_empty(),
                    "{}/{} offers {} over nothing",
                    serving.name,
                    model.name,
                    mechanism.mechanism().as_str()
                );
            }

            // Pricing is deliberately not a claim every arm makes: a
            // subscription product has no published per-token price, and
            // `None` is the fail-closed answer rather than free usage. What
            // must hold either way is that asking never errors and that a
            // price that is quoted says which reviewed record it came from.
            let priced = provider
                .prompt_cache_pricing(
                    model.name,
                    revision.into(),
                    Some(64_000),
                    crucible_models::PromptCachePricedRetention::NotSelected(
                        PromptCacheRetentionClass::ProviderDefault,
                    ),
                    REVIEWED,
                )
                .expect("a compiled record is never ambiguous");
            if let Some(pricing) = priced {
                assert!(
                    !pricing.version().is_empty() && !pricing.source_url().is_empty(),
                    "{}/{} quotes a price with no reviewed record behind it",
                    serving.name,
                    model.name
                );
            }
        }
    }
}

#[test]
fn a_configured_address_leaves_every_offered_models_cache_record_unknown() {
    // A gateway is somebody else's software wearing the vendor's shape. It may
    // cache, it may not, and the reviewed record is about the vendor's
    // endpoint rather than about whatever is answering here — so the honest
    // answer is that nothing is known, and no cache field may be inferred from
    // it. This is the half of the migration that a registry is most likely to
    // lose, because an arm is registered once and the address is read later.
    let sample = Sample::new("cache-record-custom-address");

    for serving in every() {
        let settings = sample.user(&format!(
            r#"{{"providers":{{"{}":{{"baseUrl":"https://gateway.example/v1"}}}}}}"#,
            serving.name
        ));
        let provider = built(serving, &settings);

        for model in serving.models {
            assert_eq!(
                provider.prompt_cache_capabilities(model.name).support(),
                PromptCacheSupport::Unknown,
                "{}/{} answered for an address nobody reviewed",
                serving.name,
                model.name
            );
            assert_eq!(
                provider
                    .prompt_cache_pricing(
                        model.name,
                        Some(model.name),
                        Some(64_000),
                        crucible_models::PromptCachePricedRetention::NotSelected(
                            PromptCacheRetentionClass::ProviderDefault
                        ),
                        REVIEWED,
                    )
                    .expect("a compiled record is never ambiguous"),
                None,
                "{}/{} quoted the vendor's price for somebody else's gateway",
                serving.name,
                model.name
            );
        }
    }
}

#[test]
fn one_arm_answers_differently_for_the_models_under_it() {
    // The failure this exists for is a record collapsed to the arm: one cache
    // answer for a provider, handed back for every model it serves. That
    // reads correctly at every call site and is wrong for all but one model,
    // so nothing on screen says so. These two figures are where the vendors'
    // own tables currently disagree between their models — a threshold on one
    // side, what usage is reported on the other — and both are per-model in
    // the record. Where a vendor levels its own table this moves with it;
    // where the record is collapsed, it fails.
    let settings = Settings::default();
    let anthropic = built(serving("anthropic"), &settings);
    let openai = built(serving("openai"), &settings);

    let thresholds: Vec<_> = ["claude-opus-5", "claude-sonnet-5", "claude-haiku-4-5"]
        .into_iter()
        .map(|model| {
            anthropic
                .prompt_cache_capabilities(model)
                .mechanisms()
                .first()
                .expect("a reviewed mechanism")
                .minimum_prefix_tokens()
        })
        .collect();
    assert_eq!(thresholds, [512, 1_024, 4_096]);

    assert_ne!(
        openai.prompt_cache_capabilities("gpt-5.6-sol").usage(),
        openai.prompt_cache_capabilities("gpt-5.5").usage(),
        "one generation reports what the other does not"
    );
}

#[test]
fn serving_again_reads_the_environment_it_was_handed_and_no_other() {
    // The lookup is the caller's, so that whoever sets a provider up again
    // mid-run says what environment there is. A closure that went to the
    // process for it would make every test of a switch depend on what the
    // person running the tests has exported, and would put their key into a
    // provider built by a fixture. Both halves: a variable only the handed
    // lookup holds is found, and one only the process could hold is not.
    let sample = Sample::new("serving-again-lookup");
    let settings = sample.user(&format!(
        r#"{{"providers": {{"openai": {{{}}}}}}}"#,
        crate::access::naming("CRUCIBLE_FIXTURE_ONLY_KEY")
    ));
    let stored = StoredCredentials::default();

    let handed = re_serving(
        (settings.clone(), crate::access::Rewritten::new()),
        Subscriptions::production(&crucible_auth::Renewals::new()),
        Box::new(|name| (name == "CRUCIBLE_FIXTURE_ONLY_KEY").then(|| "not-a-key".into())),
        HttpTurns::unavailable(),
        crate::content_use::Consent::new(crate::content_use::Routes::production()),
    );
    let found = handed(serving("openai"), &stored).expect("the handed variable holds a key");
    assert_eq!(
        found.source,
        CredentialSource::Environment("CRUCIBLE_FIXTURE_ONLY_KEY".into())
    );

    let empty = re_serving(
        (settings, crate::access::Rewritten::new()),
        Subscriptions::production(&crucible_auth::Renewals::new()),
        Box::new(|_| None),
        HttpTurns::unavailable(),
        crate::content_use::Consent::new(crate::content_use::Routes::production()),
    );
    for one in every() {
        assert!(
            matches!(
                empty(one, &stored),
                Err(AppError::Authentication { provider }) if &*provider == one.name
            ),
            "{} was set up from somewhere other than the lookup",
            one.name
        );
    }
}

#[test]
fn every_row_is_named_once_in_its_map_and_its_name_gives_it_back() {
    let rows = Rows::production();
    let all = rows.all();
    for row in all {
        assert_eq!(rows.of(row.kind, row.stored), Some(row), "{row:?}");
        assert_eq!(
            crucible_auth::provider_of(row.stored),
            row.provider,
            "{row:?}"
        );
        assert!(
            row.stored
                .chars()
                .all(|character| character.is_ascii_lowercase()
                    || character.is_ascii_digit()
                    || matches!(character, '.' | '-' | '@'))
                && row.stored.matches('@').count() <= 1,
            "{row:?}"
        );
    }
    for (at, one) in all.iter().enumerate() {
        for other in all.iter().skip(at + 1) {
            assert!(
                !(one.kind == other.kind && one.stored == other.stored),
                "{one:?} and {other:?} share a name"
            );
        }
    }
}

#[test]
fn only_a_row_0_43_3_knows_is_written_under_the_bare_name() {
    let rows = Rows::production();
    for row in rows.all() {
        // Under a name 0.43.3 serves sits only what 0.43.3 sends to the same
        // hosts: under `moonshot`, a kimi.com credential.
        if row.stored == "moonshot" {
            assert_eq!(row.site, Some("kimi.com"), "{row:?}");
        }
    }
    let known: Vec<(crucible_auth::Kind, &str)> = rows
        .all()
        .iter()
        .filter(|row| row.known())
        .map(|row| (row.kind, row.stored))
        .collect();
    assert_eq!(known.len(), 6, "{known:?}");
}

#[test]
fn every_provider_has_one_environment_row_and_every_row_a_served_provider() {
    let rows = Rows::production();
    for served in every() {
        let environment: Vec<&Row> = rows
            .all()
            .iter()
            .filter(|row| row.provider == served.name && row.environment)
            .collect();
        assert_eq!(environment.len(), 1, "{}", served.name);
        assert!(environment.iter().all(|row| row.list == List::Key));
        // Opened by `/login <provider>` or chosen from the list, its key is
        // written under one name: the provider's own where 0.43.3 serves the
        // provider, and the provider at a site where it does not, since only a
        // credential 0.43.3 can read sits under a bare name.
        let served_by_0_43_3 =
            matches!(served.name, "anthropic" | "google" | "moonshot" | "openai");
        assert!(
            environment
                .iter()
                .all(|row| (row.stored == row.provider) == served_by_0_43_3),
            "{}",
            served.name
        );
    }
    for row in rows.all() {
        assert!(
            every().iter().any(|served| served.name == row.provider),
            "{row:?}"
        );
    }
}

#[test]
fn every_sign_in_row_is_one_the_subscription_registry_starts_and_sends_to_its_address() {
    let rows = Rows::production();
    let subscriptions = Subscriptions::production(&crucible_auth::Renewals::new());
    let registered: Vec<(&str, &Endpoint)> = subscriptions.registered().collect();

    for row in rows
        .all()
        .iter()
        .filter(|row| row.kind == crucible_auth::Kind::Account)
    {
        assert!(!subscriptions.routes(row.stored).is_empty(), "{row:?}");
        let logins: Vec<&&Endpoint> = registered
            .iter()
            .filter(|(name, _)| *name == row.stored)
            .map(|(_, endpoint)| endpoint)
            .collect();
        assert_eq!(logins.len(), 1, "{row:?}");
        assert_eq!(
            row.address.as_ref(),
            logins.first().copied().copied(),
            "{row:?}"
        );
    }
    for (name, _) in &registered {
        assert!(
            rows.of(crucible_auth::Kind::Account, name).is_some(),
            "{name} is registered and no row gives it"
        );
    }
    for route in subscriptions.every_route() {
        assert!(
            registered.iter().any(|(name, _)| *name == route.name()),
            "{route:?} starts no registered login"
        );
    }
    let mut names: Vec<&str> = registered.iter().map(|(name, _)| *name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), registered.len(), "{registered:?}");
}

#[test]
fn the_rows_say_which_providers_sign_in_by_subscription_as_the_registry_does() {
    // The doctor asks the rows, so that it builds no login; a start asks the
    // registry. A provider the two disagree about is one whose credential the
    // doctor would say comes from somewhere a start would not take it.
    let rows = Rows::production();
    let subscriptions = Subscriptions::production(&crucible_auth::Renewals::new());
    let mut providers: Vec<&str> = every().iter().map(|one| one.name).collect();
    providers.extend(rows.all().iter().map(|row| row.provider));
    providers.extend(
        subscriptions
            .accounts()
            .iter()
            .map(|account| account.provider()),
    );
    providers.push("no-such-provider");
    for provider in providers {
        assert_eq!(
            rows.subscribes(provider),
            subscriptions.supports(provider),
            "{provider}"
        );
    }
    assert!(rows.subscribes("openai"));
    assert!(!Rows::new(Vec::new()).subscribes("openai"));
}

/// Setting a provider up again tells the run's consent what it is now served
/// on, so an origin two rows share follows the credential just stored.
#[test]
fn serving_again_tells_the_consent_what_the_provider_is_served_on() {
    use crucible_http::Hold as _;

    let sample = Sample::new("serving-again-consent");
    let stored = sample.holding(
        r#"{"version":2,"keys":{"moonshot@kimi.ai":"fabricated-kimi-ai-key"},"subscriptions":{}}"#,
    );
    let consent = crate::content_use::Consent::new(crate::content_use::Routes::production());
    consent.recorded(["key:moonshot@kimi.ai".to_owned()]);
    let model =
        crucible_http::Origin::of("https://api.kimi.ai/coding/v1/chat/completions").unwrap();
    assert!(
        consent.held(&model).is_some(),
        "nothing said what it is served on yet"
    );

    let again = re_serving(
        (Settings::default(), crate::access::Rewritten::new()),
        Subscriptions::production(&crucible_auth::Renewals::new()),
        Box::new(|_| None),
        HttpTurns::unavailable(),
        consent.clone(),
    );
    again(serving("moonshot"), &stored).expect("a stored key");

    assert_eq!(consent.held(&model), None);
}

/// What the consent reads a provider again through: from the store as it is,
/// and, where the store could not be read at all, nothing settled, so the
/// provider stays as it was to be read again.
#[test]
fn a_provider_is_read_again_from_the_store_and_an_unreadable_store_settles_nothing() {
    use crate::content_use::{Reading, Serving};

    let sample = Sample::new("resolving");
    let settings = sample.user("{}");
    let resolve = |store| {
        resolving(
            (settings.clone(), crate::access::Rewritten::new()),
            Subscriptions::production(&crucible_auth::Renewals::new()),
            &catalogue(),
            std::sync::Arc::new(|_: &str| None),
            store,
        )
    };

    let store = sample.store();
    store.keep("google", "fabricated-google-key").unwrap();
    assert_eq!(
        resolve(store.clone())("google"),
        Reading::Served(Some(Serving {
            route: Some("key:google".to_owned()),
            at: None,
        }))
    );
    store.forget("google").unwrap();
    assert_eq!(resolve(store)("google"), Reading::Served(None));

    let unreadable = Sample::new("resolving-unreadable");
    std::fs::create_dir_all(unreadable.home().join("auth.json")).unwrap();
    assert_eq!(resolve(unreadable.store())("google"), Reading::Unread);

    // Read in full, with a warning beside it that its permissions were
    // tightened: what it holds is known.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let open = Sample::new("resolving-open");
        let credentials = open.holding(
            r#"{"version":2,"keys":{"google":"fabricated-google-key"},"subscriptions":{}}"#,
        );
        drop(credentials);
        let file = open.home().join("auth.json");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(matches!(
            resolve(open.store())("google"),
            Reading::Served(Some(_))
        ));
    }
}

#[test]
fn the_registry_serves_twelve_providers_each_under_its_name_and_variable() {
    let served: Vec<_> = every()
        .iter()
        .map(|one| (one.name, one.shown, one.key))
        .collect();

    assert_eq!(
        served,
        [
            ("anthropic", "Anthropic", "ANTHROPIC_API_KEY"),
            ("deepseek", "DeepSeek", "DEEPSEEK_API_KEY"),
            ("google", "Google", "GEMINI_API_KEY"),
            ("meta", "Meta", "META_API_KEY"),
            ("mimo", "MiMo", "MIMO_API_KEY"),
            ("minimax", "MiniMax", "MINIMAX_API_KEY"),
            ("mistral", "Mistral", "MISTRAL_API_KEY"),
            ("moonshot", "MoonshotAI", "MOONSHOT_API_KEY"),
            ("openai", "OpenAI", "OPENAI_API_KEY"),
            ("qwen", "Qwen", "DASHSCOPE_API_KEY"),
            ("xai", "xAI", "XAI_API_KEY"),
            ("zai", "Z.ai", "ZAI_API_KEY"),
        ]
    );
}

#[test]
fn openai_and_anthropic_list_their_current_models_before_the_ones_they_replace() {
    let listed = |provider| -> Vec<&str> {
        serving(provider)
            .models
            .iter()
            .map(|model| model.name)
            .collect()
    };

    assert_eq!(
        listed("openai"),
        [
            "gpt-6.2-astra",
            "gpt-6.2-sol",
            "gpt-6-astra",
            "gpt-6.1-sol",
            "gpt-6.1-terra",
            "gpt-6-sol",
            "gpt-6-luna",
            "gpt-5.6-sol",
            "gpt-5.6-terra",
            "gpt-5.6-luna",
            "gpt-5.5",
        ]
    );
    assert_eq!(
        listed("anthropic"),
        [
            "claude-fable-5-2",
            "claude-fable-5-1",
            "claude-fable-5",
            "claude-opus-5-5",
            "claude-opus-5",
            "claude-sonnet-5-5",
            "claude-sonnet-5",
            "claude-haiku-5-5",
            "claude-haiku-4-5",
        ]
    );
}

#[test]
fn every_model_of_a_new_vendor_serves_the_rungs_its_reference_names() {
    use Effort::{High, Low, Max, Medium, Xhigh};
    let up_to_xhigh = &[Low, Medium, High, Xhigh][..];
    for (provider, model, served) in [
        ("openai", "gpt-6.1-sol", &Effort::LADDER[..]),
        ("openai", "gpt-6.1-terra", &Effort::LADDER[..]),
        ("openai", "gpt-6-sol", &Effort::LADDER[..]),
        ("openai", "gpt-6-luna", &Effort::LADDER[..]),
        ("anthropic", "claude-opus-5-5", &Effort::LADDER[..]),
        ("anthropic", "claude-sonnet-5-5", &Effort::LADDER[..]),
        ("anthropic", "claude-haiku-5-5", &Effort::LADDER[..]),
        ("meta", "muse-wonder-1.0", &Effort::LADDER[..]),
        ("meta", "muse-spark-1.3", &Effort::LADDER[..]),
        ("meta", "muse-ember-1.0", &Effort::LADDER[..]),
        ("meta", "muse-spark-1.3-contributor", up_to_xhigh),
        ("meta", "muse-spark-1.2", up_to_xhigh),
        ("meta", "muse-spark-1.2-contributor", up_to_xhigh),
        ("xai", "grok-4.7", up_to_xhigh),
        ("xai", "grok-4.6", up_to_xhigh),
        ("deepseek", "deepseek-flash", &[Low, High, Max][..]),
        ("deepseek", "deepseek-v4-pro", &[Low, High, Max][..]),
        ("zai", "glm-5.4", &[Low, High, Max][..]),
        ("zai", "glm-5.3", &[Low, High, Max][..]),
        ("zai", "glm-5.3-flash", &[Low, High, Max][..]),
        ("zai", "glm-5.2", &[High, Max][..]),
        ("qwen", "qwen4-max", &[Low, High, Xhigh][..]),
        ("qwen", "qwen3.8-max", &[Low, Medium, Xhigh][..]),
        ("qwen", "qwen3.8-flash", &[Low, Medium, Xhigh][..]),
        ("qwen", "qwen3.7-plus", &[][..]),
        ("qwen", "qwen3.6-plus", &[][..]),
        ("mimo", "mimo-v2.6-pro", &[][..]),
        ("mimo", "mimo-v2.6-flash", &[][..]),
        ("minimax", "MiniMax-M4", &Effort::LADDER[..]),
        ("minimax", "MiniMax-M3.1-Flash", &Effort::LADDER[..]),
        ("minimax", "MiniMax-M3", &[][..]),
        ("mistral", "mistral-large-4", &[Low, Medium, High][..]),
    ] {
        assert_eq!(
            rungs(&catalogue(), provider, model),
            served,
            "{provider}/{model}"
        );
    }
}

#[test]
fn every_offered_model_starts_at_its_native_window_and_a_new_name_at_its_provider_s() {
    // The window a name nobody has a row for starts at, and the most any
    // known one is held to where a route crucible sends to takes less than
    // the model's own window.
    let windows: Vec<_> = every()
        .iter()
        .map(|one| (one.name, one.window, one.most))
        .collect();

    assert_eq!(
        windows,
        [
            ("anthropic", 200_000, None),
            ("deepseek", 200_000, None),
            ("google", 200_000, None),
            ("meta", 200_000, None),
            ("mimo", 200_000, None),
            ("minimax", 200_000, None),
            ("mistral", 200_000, None),
            ("moonshot", 262_144, None),
            ("openai", 272_000, Some(872_000)),
            ("qwen", 200_000, None),
            ("xai", 200_000, None),
            ("zai", 200_000, None),
        ]
    );

    // Every name `/model` offers starts at the window its row gives it, or
    // under its provider's most.
    let settings = Settings::default();
    let providers = catalogue();
    for served in every() {
        for model in served.models {
            let native = facts(served.name, model.name)
                .expect("an offered model has a row")
                .window;
            assert_eq!(
                startup::window(&providers, served, model.name, &settings),
                served.most.map_or(native, |most| native.min(most)),
                "{}/{}",
                served.name,
                model.name
            );
        }
    }
}

#[test]
fn a_key_that_does_not_fit_its_row_is_refused_by_the_mark_it_carries() {
    let rows = Rows::production();
    let row = |shown: &str, list: List| {
        rows.all()
            .iter()
            .find(|row| row.shown == shown && row.list == list)
            .cloned()
            .unwrap_or_else(|| panic!("no row {shown}"))
    };
    let minimax_key = row("MiniMax · minimax.io", List::Key);
    let minimax_plan = row("MiniMax Token Plan · minimax.io", List::Subscription);
    let qwen_coding = row("Qwen Coding Plan · aliyun.com", List::Subscription);
    let qwen_token = row("Qwen Token Plan · aliyun.com", List::Subscription);
    let qwen_key = row("Qwen · aliyun.com", List::Key);
    let mimo = row("MiMo", List::Key);

    assert_eq!(
        rows.misfit(&minimax_key, "sk-cp-plan-key"),
        Some(Misfit::Unmarked("sk-api-"))
    );
    assert_eq!(
        rows.misfit(&minimax_plan, "sk-api-pay-as-you-go"),
        Some(Misfit::Unmarked("sk-cp-"))
    );
    assert_eq!(
        rows.misfit(&qwen_coding, "sk-plain-key"),
        Some(Misfit::Unmarked("sk-sp-"))
    );
    // A Token Plan key, which the pay-as-you-go address refuses.
    assert_eq!(
        rows.misfit(&mimo, "tp-token-plan-key"),
        Some(Misfit::Refused("tp-"))
    );
    assert_eq!(
        rows.misfit(&mimo, "ttp-token-plan-key"),
        Some(Misfit::Refused("ttp-"))
    );
    // A row that knows no mark of its own still refuses another row's; four
    // plan rows carry this one, at two sites, so none of them is named.
    assert_eq!(
        rows.misfit(&qwen_key, "sk-sp-plan-key"),
        Some(Misfit::Shared("sk-sp-"))
    );

    for (fits, key) in [
        (&minimax_key, "sk-api-pay-as-you-go"),
        (&minimax_plan, "sk-cp-plan-key"),
        (&qwen_coding, "sk-sp-plan-key"),
        // A Token Plan key carries the Coding Plan's mark, and nothing in it
        // tells the two apart: the vendor answers which it is.
        (&qwen_token, "sk-sp-plan-key"),
        (&qwen_key, "sk-plain-key"),
        (&mimo, "sk-mimo-key"),
        // The key MiMo Code's own sign-in makes, which carries no mark the
        // row refuses: the vendor answers whether it is served.
        (&mimo, "mimo-code-cli-key-made-by-a-sign-in"),
    ] {
        assert_eq!(rows.misfit(fits, key), None, "{} {key}", fits.shown);
    }
}

#[test]
fn the_credential_in_use_heads_the_models_it_serves() {
    let settings = Settings::default();
    let subscriptions = Subscriptions::production(&crucible_auth::Renewals::new());
    let unset = holding(&[]);
    let sample = Sample::new("credential-in-use");
    let auth = |stored| authenticating(&settings, &unset, stored, &subscriptions);

    // A ChatGPT sign-in serves every OpenAI model but the one it retired.
    let signed = sample.subscribed("openai");
    let openai = in_use(serving("openai"), auth(&signed)).expect("a sign-in");
    assert_eq!(openai.words, "ChatGPT sign-in");
    let serves = openai.serves.expect("a narrower list");
    assert!(!serves.contains(&"gpt-5.5"), "{serves:?}");
    assert!(serves.contains(&"gpt-6.1-sol"), "{serves:?}");
    assert!(serves.contains(&"gpt-6.1-terra"), "{serves:?}");

    // A plan's key serves its plan's models.
    let coding = Sample::new("credential-in-use-coding").stored("qwen@coding-plan.aliyun.com");
    let qwen = in_use(serving("qwen"), auth(&coding)).expect("a plan key");
    assert_eq!(qwen.words, "Qwen Coding Plan · aliyun.com key");
    assert_eq!(qwen.serves, Some(&["qwen3.7-plus", "qwen3.6-plus"][..]));
    let token = Sample::new("credential-in-use-token").stored("qwen@token-plan.alibabacloud.com");
    assert_eq!(
        in_use(serving("qwen"), auth(&token)).and_then(|one| one.serves),
        Some(&["qwen3.8-max", "qwen3.8-flash", "qwen3.7-plus"][..])
    );

    // A key on the row a variable's key belongs to is an API key, and serves
    // every model.
    let keyed = Sample::new("credential-in-use-key").stored("qwen@alibabacloud.com");
    assert_eq!(
        in_use(serving("qwen"), auth(&keyed)),
        Some(InUse {
            words: "API key".to_owned(),
            serves: None
        })
    );

    // A key from the variable is named by the variable.
    let nothing = StoredCredentials::default();
    let exported = holding(&["DEEPSEEK_API_KEY"]);
    assert_eq!(
        in_use(
            serving("deepseek"),
            authenticating(&settings, &exported, &nothing, &subscriptions)
        ),
        Some(InUse {
            words: "DEEPSEEK_API_KEY".to_owned(),
            serves: None
        })
    );
    assert_eq!(in_use(serving("deepseek"), auth(&nothing)), None);
}

/// The line a Qwen key refused for belonging to the other site names the row
/// it was given on by the address it was sent to; that name is the row's own,
/// and the key from the environment is the international key row's.
#[test]
fn every_qwen_row_is_named_by_its_address_as_the_row_shows_it() {
    let rows = Rows::production();
    let qwen: Vec<&Row> = rows
        .all()
        .iter()
        .filter(|row| row.provider == "qwen")
        .collect();
    assert_eq!(qwen.len(), 6);
    for row in qwen {
        let address = row
            .address
            .as_ref()
            .expect("every Qwen row names its address");
        assert_eq!(Qwen::row(address), Some(row.shown), "{}", row.stored);
    }
    let environment = rows.environment("qwen").expect("a row for the variable");
    assert_eq!(environment.shown, "Qwen · alibabacloud.com");
    assert_eq!(environment.address, Some(Qwen::KEY_INTL));
}

/// What a row's credential serves is written apart from what its provider
/// offers, and `/model` keeps only the names in both: a name in one and not
/// the other would hide a model without a word.
#[test]
fn every_model_a_row_serves_is_one_its_provider_offers() {
    let providers = catalogue();
    for row in Rows::production().all() {
        let Some(serves) = row.serves() else {
            continue;
        };
        let offered = crate::startup::served(&providers, row.provider)
            .unwrap_or_else(|_| panic!("{} is offered", row.provider));
        for name in serves {
            assert!(
                offered.models.iter().any(|model| model.name == *name),
                "{} serves {name}, which {} does not offer",
                row.shown,
                row.provider
            );
        }
    }
}

/// A `MiniMax` plan key and a `MiniMax` pay-as-you-go key reach the same address,
/// so only the row's name tells `/model` and `/login` which is held.
#[test]
fn a_minimax_plan_key_is_named_apart_from_a_minimax_api_key() {
    let rows = Rows::production();
    let plans: Vec<&str> = rows
        .all()
        .iter()
        .filter(|row| row.provider == "minimax" && row.list == List::Subscription)
        .map(|row| row.shown)
        .collect();
    assert_eq!(
        plans,
        [
            "MiniMax Token Plan · minimax.io",
            "MiniMax Token Plan · minimaxi.com"
        ]
    );

    let settings = Settings::default();
    let subscriptions = Subscriptions::production(&crucible_auth::Renewals::new());
    let unset = holding(&[]);
    let words = |sample: &str, stored: &str| {
        let held = Sample::new(sample).stored(stored);
        let auth = authenticating(&settings, &unset, &held, &subscriptions);
        in_use(serving("minimax"), auth)
            .map_or_else(|| panic!("{stored} is in use"), |one| one.words)
    };
    let plan = words("minimax-named-plan", "minimax@token-plan.minimaxi.com");
    let key = words("minimax-named-key", "minimax@minimaxi.com");
    assert_eq!(plan, "MiniMax Token Plan · minimaxi.com key");
    assert_ne!(plan, key);
}

/// A default is a model its provider offers, so `/model` shows what a login
/// asked for among the models it lists.
#[test]
fn every_default_is_one_of_its_provider_s_models() {
    for one in every() {
        assert!(
            one.models.iter().any(|model| model.name == one.default),
            "{}'s default {} is not among its models",
            one.name,
            one.default
        );
    }
}

/// A credential that serves only some of its provider's models serves the
/// default, so a login with it is not answered with a refusal.
#[test]
fn every_credential_that_narrows_the_models_serves_the_default() {
    let providers = catalogue();
    for row in ROWS {
        let Some(serves) = row.serves() else {
            continue;
        };
        let default = offered(&providers)
            .find(|one| one.name == row.provider)
            .expect("a row's provider is offered")
            .default;
        assert!(
            serves.contains(&default),
            "{} serves {serves:?}, not {default}",
            row.shown
        );
    }
}

/// Each default and the rung its rule derives, as approved.
#[test]
fn every_default_is_asked_at_the_approved_rung() {
    let providers = catalogue();
    let defaulted: Vec<_> = offered(&providers)
        .map(|one| {
            (
                one.name,
                one.default,
                default_rung(&rungs(&providers, one.name, one.default)),
            )
        })
        .collect();
    assert_eq!(
        defaulted,
        [
            ("anthropic", "claude-opus-5-5", Some(Effort::Medium)),
            ("deepseek", "deepseek-v4-pro", Some(Effort::High)),
            ("google", "gemini-4-hydrogen", Some(Effort::Medium)),
            ("meta", "muse-spark-1.3", Some(Effort::Medium)),
            ("mimo", "mimo-v2.6-pro", None),
            ("minimax", "MiniMax-M3", None),
            ("mistral", "mistral-large-4", Some(Effort::Medium)),
            ("moonshot", "k3", Some(Effort::High)),
            ("openai", "gpt-6.1-sol", Some(Effort::Medium)),
            ("qwen", "qwen3.7-plus", None),
            ("xai", "grok-4.7", Some(Effort::Medium)),
            ("zai", "glm-5.4", Some(Effort::High)),
        ]
    );
}

/// Medium where it is served, else the first rung above it, else the
/// strongest below it, and none where there are none.
#[test]
fn a_default_rung_is_medium_or_the_nearest_above_it() {
    use Effort::{High, Low, Max, Medium, Xhigh};
    assert_eq!(default_rung(&[Low, Medium, High]), Some(Medium));
    assert_eq!(default_rung(&[Low, High, Max]), Some(High));
    assert_eq!(default_rung(&[Max, Xhigh]), Some(Xhigh));
    assert_eq!(default_rung(&[Low]), Some(Low));
    assert_eq!(default_rung(&[]), None);
}
