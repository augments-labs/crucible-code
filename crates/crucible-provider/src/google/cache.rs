//! Reviewed Interactions implicit-cache contract and standard API token prices.
//!
//! No explicit cache handles or opt-out controls exist on this route. Prices are
//! published standard paid-tier estimates, not account invoices. Native-tool
//! allowances and charges are unknown, and custom recipients have no prices.

use super::{PROTOCOL, VENDOR_URL};
use crucible_models::{
    PriceRate, PromptCacheCapabilities, PromptCacheContent, PromptCacheMechanismCapability,
    PromptCachePricing, PromptCacheProvenance, PromptCacheRates, Request,
    StatefulTransportCapability, UsageRate,
};
use crucible_types::{
    PricingCurrency, PricingDate, PricingUnit, PromptCacheEncoding, PromptCacheIneligibleReason,
    PromptCacheMechanism, PromptCacheRetentionClass, PromptCacheUsageReporting,
};

const REVIEWED: PricingDate = PricingDate::new(2026, 9, 6);
const CHANGE: PricingDate = PricingDate::new(2027, 1, 1);
/// The day the Gemini 4 models' model, caching and pricing pages were read.
const GEMINI_4_REVIEWED: PricingDate = PricingDate::new(2026, 12, 7);
const CONTENT: &[PromptCacheContent] = &[
    PromptCacheContent::Text,
    PromptCacheContent::Tools,
    PromptCacheContent::Images,
    PromptCacheContent::Documents,
    PromptCacheContent::Audio,
    PromptCacheContent::Video,
];

fn reviewed(model: &str) -> Option<&'static str> {
    match model {
        "gemini-4-carbon" => Some("gemini-4-carbon"),
        "gemini-4-neon" => Some("gemini-4-neon"),
        "gemini-4-hydrogen" => Some("gemini-4-hydrogen"),
        "gemini-3.8-flash" => Some("gemini-3.8-flash"),
        "gemini-3.6-flash" => Some("gemini-3.6-flash"),
        "gemini-3.1-pro-preview" => Some("gemini-3.1-pro-preview"),
        _ => None,
    }
}

/// A Gemini 4 model's Standard price per million tokens: input, implicit
/// cache read and output, from the pricing page read 2026-12-07, which gives
/// no band by prompt length and no dated change for any of them.
fn gemini_4(model: &str) -> Option<(u64, u64, u64)> {
    match model {
        "gemini-4-carbon" => Some((4_000_000_000, 200_000_000, 20_000_000_000)),
        "gemini-4-neon" => Some((3_000_000_000, 150_000_000, 15_000_000_000)),
        "gemini-4-hydrogen" => Some((1_500_000_000, 75_000_000, 7_500_000_000)),
        _ => None,
    }
}

pub(super) fn capabilities(model: &str) -> PromptCacheCapabilities {
    let Some(model) = reviewed(model) else {
        return PromptCacheCapabilities::unknown("unreviewed model");
    };
    let automatic = PromptCacheMechanismCapability::automatic_prefix(4096, false, false, CONTENT)
        .with_retentions(&[PromptCacheRetentionClass::ProviderDefault]);
    // The caching page says "all Gemini 4 models support implicit caching
    // only" and gives each a 4,096-token minimum; read 2026-12-07.
    let (day, version) = if gemini_4(model).is_some() {
        ("2026-12-07", "google-interactions-cache-2026-12-07")
    } else {
        ("2026-09-06", "google-interactions-cache-2026-09-06")
    };
    PromptCacheCapabilities::supported(
        version,
        Some(model),
        PromptCacheProvenance::new(
            "https://ai.google.dev/gemini-api/docs/caching",
            day,
            version,
        ),
        StatefulTransportCapability::Unsupported,
        &[automatic],
        PromptCacheUsageReporting::ReadTokens,
    )
}

pub(super) fn encoding(request: &Request<'_>) -> PromptCacheEncoding {
    let Some(selected) = request
        .prompt_cache
        .and_then(|cache| cache.selection.selected())
    else {
        return PromptCacheEncoding::NoControlIntended;
    };
    match selected.mechanism() {
        PromptCacheMechanism::AutomaticPrefix | PromptCacheMechanism::ProviderManagedUsageOnly => {
            PromptCacheEncoding::NoExtraControlEncoded
        }
        PromptCacheMechanism::ExplicitBreakpoints | PromptCacheMechanism::PersistentContent => {
            PromptCacheEncoding::Failed(PromptCacheIneligibleReason::Unsupported)
        }
    }
}

pub(super) fn pricing(
    model: &str,
    revision: Option<&str>,
    tokens: Option<u64>,
    retention: PromptCacheRetentionClass,
    at: PricingDate,
) -> Option<PromptCachePricing> {
    let model = reviewed(model)?;
    let tokens = tokens?;
    let current = gemini_4(model);
    if revision != Some(model)
        || at
            < if current.is_some() {
                GEMINI_4_REVIEWED
            } else {
                REVIEWED
            }
        || retention != PromptCacheRetentionClass::ProviderDefault
    {
        return None;
    }
    let pro = model == "gemini-3.1-pro-preview";
    let (input, read, output) = if let Some(rates) = current {
        rates
    } else if pro {
        if tokens > 200_000 {
            (4_000_000_000, 400_000_000, 18_000_000_000)
        } else {
            (2_000_000_000, 200_000_000, 12_000_000_000)
        }
    } else if at < CHANGE {
        (750_000_000, 75_000_000, 3_750_000_000)
    } else {
        (1_500_000_000, 150_000_000, 7_500_000_000)
    };
    let mut price = PromptCachePricing::new(
        PROTOCOL,
        VENDOR_URL,
        model,
        Some(model),
        if current.is_some() {
            GEMINI_4_REVIEWED
        } else if !pro && at >= CHANGE {
            CHANGE
        } else {
            REVIEWED
        },
        if current.is_some() {
            "google-standard-2026-12-07"
        } else {
            "google-standard-2026-09-06"
        },
        "https://ai.google.dev/gemini-api/docs/pricing",
        PricingCurrency::new("USD"),
        PricingUnit::MillionTokens,
        PromptCacheRates {
            uncached_input: UsageRate::priced(PriceRate::per_million(input)),
            cache_read: UsageRate::priced(PriceRate::per_million(read)),
            output: UsageRate::priced(PriceRate::per_million(output)),
            cache_write_or_creation: UsageRate::NotApplicable,
            cache_write_extended: UsageRate::Unknown,
            reasoning: UsageRate::NotApplicable,
            storage: UsageRate::NotApplicable,
            other: UsageRate::Unknown,
        },
    );
    if pro {
        price = if tokens > 200_000 {
            price.with_input_band(200_001, None)
        } else {
            price.with_input_band(0, Some(200_000))
        };
    } else if current.is_none() && at < CHANGE {
        price = price.through(PricingDate::new(2026, 12, 31));
    }
    Some(price)
}
