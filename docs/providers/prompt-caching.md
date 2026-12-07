# Prompt caching

Prompt caching lets a provider reuse an identical logical prompt prefix. It is
an optimization inside a provider request: crucible still sends the request,
still asks the model for a new answer, and still preserves the complete logical
instructions, visible tools, transcript, attachments and model parameters.
It is not response caching, conversation storage, compaction,
`previous_response_id` or connection reuse.

## The default

Prompt caching is on by default through each provider's own reviewed mechanism.
The default policy is `prefer`, session-isolated, provider-default retention,
and forbids persistent cached-content resources.

| Provider | Default behavior | Request change |
| --- | --- | --- |
| OpenAI | Provider-managed implicit prefix caching | An opaque, derived routing key scoped to the session by default. |
| Anthropic | Automatic short-lived prefix caching | Top-level `cache_control: {"type":"ephemeral"}`. |
| Google Gemini | Provider-managed implicit prefix caching | No additional cache field or remote cached-content resource. |
| Moonshot/Kimi | Provider-managed automatic context caching | An opaque, derived `prompt_cache_key` scoped to the session by default; Kimi manages cache creation and lifetime. |
| Meta, xAI | Provider-managed automatic prefix caching | An opaque, derived `prompt_cache_key` scoped to the session by default; the vendor manages cache creation and lifetime. |
| Mistral | Provider-managed prefix caching in 64-token blocks | An opaque, derived `prompt_cache_key` scoped to the session by default; Mistral says the key raises the chance of a hit without guaranteeing one. |
| DeepSeek, Z.ai, Qwen, MiMo, MiniMax | Provider-managed automatic prefix caching | None. These vendors take no cache field on the route crucible uses; crucible reads the cached-token count each answer reports. |

Only exact built-in endpoint/model records advertise support. A custom
`baseUrl`, proxy route or unreviewed model is `unknown`; crucible sends no
speculative cache field. `prefer` then sends the unchanged request.

`observeOnly` explicitly asks crucible to add no cache control. It does not
promise that a provider with unavoidable automatic caching will stop caching.
`require` fails before a request when no reviewed, policy-permitted mechanism is
eligible. `prohibit` also fails before sending unless the exact provider/model
record has a real cache opt-out that the adapter can encode.

## Configuration

The `promptCaching` object is policy, not a place for provider wire fields:

```json
{
  "promptCaching": {
    "mode": "prefer",
    "allowedMechanisms": ["automaticPrefix", "explicitBreakpoints"],
    "isolationScope": "session",
    "requestedRetention": {
      "class": "ephemeral",
      "maxSeconds": 1800
    },
    "persistentResources": { "mode": "forbid" },
    "namespace": "personal-agent"
  }
}
```

The canonical values are:

- `mode`: `observeOnly`, `prefer`, `require`, `prohibit`
- `allowedMechanisms`: `providerManagedUsageOnly`, `automaticPrefix`,
  `explicitBreakpoints`, `persistentContent`
- `isolationScope`: `run`, `session`, `workspace`, `user`
- retention `class`: `providerDefault`, `ephemeral`, `extended`
- persistent-resource `mode`: `forbid`, `reuse`, `create`, `require`

`maxSeconds` is a hard ceiling, not a promise that a provider offers that exact
TTL: a mechanism whose record says it keeps the class longer than the ceiling
is not selected. Extended retention and resource creation must originate in the user
configuration. Project and local project files can only narrow inherited mode,
mechanisms, isolation, retention and resource authority; they cannot turn
caching on, broaden sharing, lengthen retention, choose a namespace or
authorize a remote resource.

Persistent resources are a separate opt-in. The default performs no startup
request, creates no cleanup worker and creates no local cache directory. When
explicitly authorized, crucible stores only bounded resource metadata in an
owner-only user directory. Prompt text, responses and credentials are never
stored there. Provider and owner identities are retained only as redacted
digests. Model, provider and active-credential switches run one bounded cleanup
pass for the current run/session's exclusive resources before the switch;
workspace- and user-shared resources remain until explicit cleanup or expiry.

Use `/cache` or `/cache inspect` to see the resolved policy, declared support,
predicted eligibility, actual wire encoding, request disposition,
provider-reported outcome, normalized usage/cost and redacted resource state.
Use `/cache cleanup` for one bounded, cancellable cleanup pass. A cache read is
called a hit only when provider-reported usage says so; a local fingerprint
match or accepted request is not a hit.

A provider that reports apart the part of its cache writes kept for its longer
retention class has that part shown in `/usage`'s token row, as `kept longer`,
and on `/cache`'s normalized-usage line. The part is counted inside the cache
write total, never added to it. OpenAI reports it as `ttl_12h_tokens`, beside
`ttl_30m_tokens`, and a response whose two parts do not add up to its write
total is refused. Where a provider does not say, `/usage` leaves the part out
and `/cache` reads `kept longer=unknown`.

## Shipped capability records

Each record's official source and version are compiled into its adapter, so
ordinary startup never scrapes mutable documentation.

| Adapter and exact models | Mechanisms | Official source | Record version |
| --- | --- | --- | --- |
| OpenAI Responses: `gpt-6-astra` | implicit caching and up to four explicit input-content breakpoints on the public API; the 12-hour lifetime, asked under `extended` when `maxSeconds` is 43,200 or more | [OpenAI prompt caching](https://developers.openai.com/api/docs/guides/prompt-caching) | `openai-prompt-cache-2026-09-06` |
| Anthropic Messages: `claude-fable-5-2` | automatic control and up to four legal block breakpoints; 5-minute and 1-hour classes | [Anthropic preserved thinking](https://platform.claude.com/docs/en/build-with-claude/preserved-thinking) | `anthropic-prompt-cache-2026-12-07` |
| Anthropic Messages: `claude-fable-5-1` | automatic control and up to four legal block breakpoints; 5-minute and 1-hour classes | [Anthropic preserved thinking](https://platform.claude.com/docs/en/build-with-claude/preserved-thinking) | `anthropic-prompt-cache-2026-09-06` |
| Google Interactions: `gemini-3.8-flash`, `gemini-3.6-flash`, `gemini-3.1-pro-preview` | implicit caching; no explicit cache resource or retention control on this route | [Google caching](https://ai.google.dev/gemini-api/docs/caching) | `google-interactions-cache-2026-09-06` |
| Google Interactions: `gemini-4-carbon`, `gemini-4-neon`, `gemini-4-hydrogen` | implicit caching only; 4,096-token minimum; cache read $0.20, $0.15 and $0.075 per million tokens | [Google caching](https://ai.google.dev/gemini-api/docs/caching) | `google-interactions-cache-2026-12-07` |
| OpenAI Responses: `gpt-5.6-sol`, `gpt-5.6-terra`, `gpt-5.6-luna` | implicit automatic caching; up to four explicit input-content breakpoints on the public API; the 12-hour lifetime, asked under `extended` when `maxSeconds` is 43,200 or more | [OpenAI prompt caching](https://developers.openai.com/api/docs/guides/prompt-caching) | `openai-prompt-cache-2026-08-31` |
| OpenAI Responses: `gpt-5.5` | implicit automatic caching; optional documented 24-hour retention | [OpenAI prompt caching](https://developers.openai.com/api/docs/guides/prompt-caching) | `openai-prompt-cache-2026-08-31` |
| Anthropic Messages: `claude-fable-5`, `claude-opus-5`, `claude-sonnet-5`, `claude-haiku-4-5` | top-level automatic control and up to four explicit block breakpoints; 5-minute and 1-hour classes | [Anthropic prompt caching](https://platform.claude.com/docs/en/build-with-claude/prompt-caching), [tool use](https://platform.claude.com/docs/en/agents-and-tools/tool-use/tool-use-with-prompt-caching) | `anthropic-prompt-cache-2026-08-31` |
| OpenAI Responses: `gpt-6.1-sol`, `gpt-6-sol`, `gpt-6-luna` | implicit automatic caching; up to four explicit input-content breakpoints on the public API; the 12-hour lifetime, asked under `extended` when `maxSeconds` is 43,200 or more | [OpenAI prompt caching](https://developers.openai.com/api/docs/guides/prompt-caching) | `openai-prompt-cache-2026-10-01` |
| OpenAI Responses: `gpt-6.2-astra`, `gpt-6.2-sol` | implicit automatic caching; up to four explicit input-content breakpoints on the public API; the default 30-minute lifetime, written at 1.25x the input rate; the 12-hour lifetime, asked under `extended` when `maxSeconds` is 43,200 or more | [OpenAI prompt caching](https://developers.openai.com/api/docs/guides/prompt-caching), [`gpt-6.2-sol`](https://developers.openai.com/api/docs/models/gpt-6.2-sol) | `openai-prompt-cache-2026-12-07` |
| OpenAI Responses: `gpt-6.1-terra` | implicit automatic caching; up to four explicit input-content breakpoints on the public API; the default 30-minute lifetime, written at 1.25x the input rate; the 12-hour lifetime, asked under `extended` when `maxSeconds` is 43,200 or more | [OpenAI prompt caching](https://developers.openai.com/api/docs/guides/prompt-caching), [`gpt-6.1-terra`](https://developers.openai.com/api/docs/models/gpt-6.1-terra) | `openai-prompt-cache-2026-11-05` |
| Anthropic Messages: `claude-opus-5-5`, `claude-sonnet-5-5` | top-level automatic control and up to four explicit block breakpoints; 5-minute and 1-hour classes | [Anthropic prompt caching](https://platform.claude.com/docs/en/build-with-claude/prompt-caching) | `anthropic-prompt-cache-2026-10-01` |
| Anthropic Messages: `claude-haiku-5-5` | top-level automatic control and up to four explicit block breakpoints; 5-minute and 1-hour classes | [Anthropic prompt caching](https://platform.claude.com/docs/en/build-with-claude/prompt-caching) | `anthropic-prompt-cache-2026-10-16` |
| Meta Responses: `muse-spark-1.3`, `muse-spark-1.3-contributor`, `muse-spark-1.2`, `muse-spark-1.2-contributor` | automatic prefix caching with a routing key | [Meta prompt caching](https://dev.meta.ai/docs/prompt-caching) | `meta-prompt-cache-2026-10-01` |
| Meta Responses: `muse-wonder-1.0` | automatic prefix caching with a routing key; the page gives no smallest cached prefix for any model | [Meta prompt caching](https://dev.meta.ai/docs/prompt-caching) | `meta-prompt-cache-2026-11-05` |
| Meta Responses: `muse-ember-1.0` | automatic prefix caching with a routing key; the page gives no smallest cached prefix for any model | [Meta prompt caching](https://dev.meta.ai/docs/prompt-caching) | `meta-prompt-cache-2026-12-07` |
| xAI Responses: `grok-4.7`, `grok-4.6` | automatic prefix caching with a routing key | [xAI prompt caching](https://docs.x.ai/developers/advanced-api-usage/prompt-caching) | `xai-prompt-cache-2026-10-01` |
| DeepSeek Chat Completions: `deepseek-flash`, `deepseek-v4-pro` | provider-managed caching, reported usage only | [DeepSeek context caching](https://api-docs.deepseek.com/guides/kv_cache) | `deepseek-prompt-cache-2026-10-01` |
| Z.ai Chat Completions: `glm-5.4` | provider-managed caching, reported usage only | [Z.ai context caching](https://docs.z.ai/guides/capabilities/cache) | `zai-prompt-cache-2026-12-07` |
| Z.ai Chat Completions: `glm-5.3`, `glm-5.3-flash`, `glm-5.2` | provider-managed caching, reported usage only | [Z.ai context caching](https://docs.z.ai/guides/capabilities/cache) | `zai-prompt-cache-2026-10-01` |
| Qwen Chat Completions: `qwen4-max` | provider-managed caching, reported usage only | [Model Studio context cache](https://www.alibabacloud.com/help/en/model-studio/context-cache) | `qwen-prompt-cache-2026-12-07` |
| Qwen Chat Completions: `qwen3.8-max`, `qwen3.8-flash`, `qwen3.7-plus`, `qwen3.6-plus` | provider-managed caching, reported usage only | [Model Studio context cache](https://www.alibabacloud.com/help/en/model-studio/context-cache) | `qwen-prompt-cache-2026-10-01` |
| MiMo Chat Completions: `mimo-v2.6-pro`, `mimo-v2.6-flash` | provider-managed caching, reported usage only | [MiMo pricing](https://mimo.mi.com/static/docs/price/pay-as-you-go.md) | `mimo-prompt-cache-2026-10-01` |
| MiniMax Chat Completions: `MiniMax-M4` | provider-managed caching from 512 input tokens, reported usage only | [MiniMax prompt caching](https://platform.minimax.io/docs/api-reference/text-prompt-caching) | `minimax-prompt-cache-2026-12-07` |
| MiniMax Chat Completions: `MiniMax-M3.1-Flash` | provider-managed caching from 512 input tokens, reported usage only | [MiniMax prompt caching](https://platform.minimax.io/docs/api-reference/text-prompt-caching) | `minimax-prompt-cache-2026-11-05` |
| MiniMax Chat Completions: `MiniMax-M3` | provider-managed caching from 512 input tokens, reported usage only | [MiniMax prompt caching](https://platform.minimax.io/docs/api-reference/text-prompt-caching) | `minimax-prompt-cache-2026-10-01` |
| Mistral Chat Completions: `mistral-large-4` | prefix caching in 64-token blocks with a routing key; cached tokens cost 10% of the input price; no lifetime stated | [Mistral prompt caching](https://docs.mistral.ai/inference/conversations/advanced/prompt-caching) | `mistral-prompt-cache-2026-11-05` |
| Moonshot/Kimi Chat Completions: `k3.1-pro`, `k3.1-pro-highspeed`, `k3`, `k3-256k`, `kimi-for-coding`, `kimi-for-coding-highspeed` | provider-managed automatic caching after the documented prefix minimum, with a stable routing key for agent sessions | [Kimi context caching](https://platform.kimi.ai/docs/guide/use-context-caching-feature-of-kimi-api) and [Chat Completions API](https://platform.kimi.ai/docs/api/chat) | `kimi-prompt-cache-2026-08-31` |

`gpt-6.1-terra` is priced at $1.00 input, $0.05 cached, $1.25 per million for
a 30-minute cache write and $5.00 output, and OpenAI states that "Prompts with
more than 272K input tokens are priced at 2x input and cache rates and 1.5x
output for the full request"; the record carries both bands. The model's page
does not say whether PDFs are accepted, so the models table keeps the
database's text, image and PDF.

`gpt-6.2-astra` is priced at $8.00 input, $0.40 cached, $10.00 per million
for a 30-minute cache write, $20.00 for a 12-hour one and $40.00 output, and
`gpt-6.2-sol` at $2.00, $0.10, $2.50, $5.00 and $10.00 (read 7 Dec 2026); over
272K input tokens both double their input and cache rates and charge 1.5x for
output. GPT-6.2 puts top-level instructions after the input and bills them
uncached, so the system prompt crucible sends there is billed at the full input
rate on every request.

OpenAI's prompt-caching guide (read 11 Nov 2026) offers `gpt-6-astra`,
`gpt-6.1-sol`, `gpt-6.1-terra`, `gpt-6-sol`, `gpt-6-luna`, `gpt-5.6-sol`,
`gpt-5.6-terra` and `gpt-5.6-luna` a 12-hour minimum lifetime on the public
API, as it does `gpt-6.2-astra` and `gpt-6.2-sol` (read 7 Dec 2026),
written at 2.5x the input rate: for `gpt-6.1-terra`, $2.50 per million up
to 272K input tokens and $5.00 above. Each of them is asked for it, as
`prompt_cache_options.ttl` `"12h"`, only when the retention class is
`extended` and `maxSeconds` is 43,200 or more, since OpenAI keeps such an entry
at least that long; under a smaller ceiling an extended policy selects no
mechanism for these models. The `ChatGPT` subscription route and a configured
address never ask for it. The part of a write OpenAI reports as
`ttl_12h_tokens` is charged at the 12-hour rate and the rest at the 30-minute
rate; a request that did not ask for the 12-hour write is never priced as one,
and a 12-hour part reported on such a request leaves its cost incomplete.

Kimi's caching is automatic for `k3.1-pro` and `k3.1-pro-highspeed` as for the
other Kimi models, with a default lifetime of 5 minutes (read 5 Nov 2026); the
record names no lifetime of its own and carries no price, since Kimi Code
bills a plan's quota.

Every OpenAI model crucible offers is priced on the public API, from the
current [OpenAI pricing](https://developers.openai.com/api/docs/pricing); the
records for `gpt-6.2-astra`, `gpt-6.2-sol`, `gpt-6-astra`, `gpt-6.1-terra`, `gpt-6.1-sol`, `gpt-6-sol`,
`gpt-6-luna` and `gpt-5.5` also cite the model's own page. The pages of
`gpt-6.1-sol`, `gpt-6-sol` and `gpt-6-luna` were read on 11 Nov 2026, and their
records carry the same two bands and the 30-minute write as `gpt-6.1-terra`.
The Anthropic record uses the pricing table in the prompt-caching guide. Pricing is selected only for an exact protocol,
endpoint, model, revision, date, retention class and input band: Claude Haiku
5.5's prompt pays Anthropic's higher prices once it is over 100,000 tokens,
its cache reads and writes counted in. Subscription
billing and Moonshot membership billing remain unknown rather than being
invented as token prices.

For the seven vendors added in 0.44, what no source settled is said here
rather than guessed at. None of Meta, xAI, DeepSeek, Z.ai or MiMo publishes
the smallest prefix it caches, so crucible's records assume no hit below 1,024
tokens, the floor Qwen publishes for its own. Qwen
lists `qwen3.6-plus` on neither of its implicit cache's lists while that
model's own page says it takes one, so crucible claims only the reading of
what an answer reports for it. Qwen does not document caching at its plan
addresses, Z.ai and MiniMax state no cache lifetime, and MiMo's examples never
show whether its cached count lies inside the prompt's; crucible reads it as
inside. Qwen's explicit `cache_control` markers are not written.

Mistral, added later, states no cache lifetime and does not say whether a
prompt is cached without the key, so crucible sends the session's key
whenever it has one and claims a hit only from the cached count an answer
reports.

Private continuation is distinct from a cache hit. Compatible Google and Astra
native history is replayed in order; Fable thinking whose bound prefix was
rewritten by compaction or pruning is omitted. Public text and settled tool
results remain available, but prefix changes can reduce cache reuse. Only the
provider's reported cached-token usage proves a hit. Native web-tool charges
and account-specific allowances are not inferred from token prices.

Persistent-storage quantities, when a future lifecycle adapter reports them,
are priced in token-hours rather than raw tokens. A same-currency total may
therefore combine token and token-hour rate provenance; missing storage usage
or pricing keeps the dependent total unknown.

## Protocol references

Additional official protocol documentation is listed below. Gemini's shipped
Interactions route is described above; these links do not imply that Crucible
ships the other adapters.

- [Azure OpenAI](https://learn.microsoft.com/en-us/azure/foundry/openai/how-to/prompt-caching)
- [Gemini API](https://ai.google.dev/gemini-api/docs/caching) and
  [Vertex AI](https://docs.cloud.google.com/vertex-ai/generative-ai/docs/context-cache/context-cache-overview)
- [Amazon Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/prompt-caching.html)
- [DeepSeek](https://api-docs.deepseek.com/guides/kv_cache/)
- [Mistral](https://docs.mistral.ai/studio/conversations/advanced/prompt-caching)
- [Groq](https://console.groq.com/docs/prompt-caching)
- [xAI](https://docs.x.ai/developers/advanced-api-usage/prompt-caching)
- [OpenRouter](https://openrouter.ai/docs/guides/best-practices/prompt-caching)

## Adapter conformance

An adapter must keep vendor fields inside its own wire module, intersect its
current encoding/parsing ability with an exact endpoint/model record, and leave
custom routes unknown until their upstream semantics are resolved. It must
prove default and `observeOnly` wire behavior, legal bounded controls, inclusive
versus disjoint usage accounting, unknown-preserving pricing, retry/cancellation
attempt identity, and redaction of keys, handles, prompt content and
credentials. Stateful response continuation remains a separate capability and
never satisfies prompt-cache support.
