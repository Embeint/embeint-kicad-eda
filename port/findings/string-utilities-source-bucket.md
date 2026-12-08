# String utilities source bucket

Scope: `common.application.ui.p035`, all 53 recorded definitions in
`common/string_utils.cpp:1:2039`, at pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`. Later stacked-pin counting and
variant helpers belong to p036 and are unchanged. The source and header SHA256s
are checked by the native closure test. The complete source remains compiled
once by its accepted `font-reference` owner; the new request adapter has one
separate static library linked by both drivers. Existing numeric formatting,
canonical WxString, UTF conversion and evaluator helpers are reused, with no
new external dependency.

## Operation audit

Every row retains the source body and continuation. The public corpus uses
fixed seeds, Unicode code-unit arrays, embedded NULs and exact f64 bit strings.
Statuses and output mutations are compared independently.

| Owned source symbols | Rust body and tested observations | Remaining qualification |
| --- | --- | --- |
| IsFullFileNameValid | text::full_filename_valid; forbidden characters and Windows drive/slash branch | Production platform filename host; Windows branch recording-host tests |
| ConvertToNewOverbarNotation | text::new_overbar; unmatched/nested braces, doubled tildes, terminators | None in algorithm |
| ConvertSmartQuotesAndDashes | text::smart_quotes; substitutions and changed flag | None in algorithm |
| codePointAt | text::code_point_at; ordinary, surrogate-pair and isolated-surrogate units | Native wx representation is explicit |
| extendsCluster, isVirama, SplitGraphemeClusters | text::{extends_cluster,is_virama,grapheme_clusters}; join/mark continuation and variation selectors | Non-ASCII HarfBuzz category/combining-class hosts |
| EscapeString | escaping::escape_string; all 16 defined enum values, every escape context and default | Values outside 0..15 refused before native cast |
| UnescapeString | escaping::unescape_string; recursive tokens, formatting variables, unterminated tokens | Bounded reached recursion, 128 levels |
| TitleCaps, InitialCaps | text::{title_caps,initial_caps}; empty words, whitespace, case and word order | Production locale case host |
| ReadDelimitedText (wxString*) | escaping::read_delimited_wide; quotes, backslashes, NUL, consumed offset and UTF fallback | Production current-encoding host |
| ReadDelimitedText (char*) | escaping::{read_delimited_bytes,read_delimited_in_buffer}; nonpositive/one-byte capacity, read-before-capacity order and legal overlap | Caller allocation bounds checked |
| EscapedUTF8 | escaping::escaped_utf8; quotes, backslashes and retained newline bug | Canonical wx assertion host for invalid units |
| EscapeHTML, UnescapeHTML | escaping::{escape_html,unescape_html}; named/decimal/hex entities, ignored conversion status, NUL | Production regex/locale host; diagnostic exact primitives |
| RemoveHTMLTags, LinkifyHTML, IsURL | escaping::{remove_html_tags,linkify_html,is_url}; regex replacement tails, caseless schemes, NUL and second regex call | Production regex host and invalid-Unicode errors |
| NoPrintableChars, PrintableCharCount | text::{no_printable_chars,printable_count}; trim, tab, subscript/overbar nesting | Production whitespace host |
| StrPurge | text::str_purge; null and interior offsets, leading/trailing whitespace and full buffer mutation | Before-allocation empty-string pointer refused |
| GetLine | text::{get_line,get_line_buffer_counter}; FILE position, skipped comments, counter, EOF buffer, strtok mutation and pointer identity | Host FILE service; legal char/int overlap uses native-endian byte view |
| GetISO8601CurrentDateTime | text::current_iso_datetime; Now then FormatISOCombined('T') | Scripted genuine native wx clock body; real current-time probe blocked |
| StrNumCmp | text::str_num_cmp; numeric runs, exhaustion, case sensitivity and reached intermediate overflow | Production locale host; signed overflow refused |
| WildCompareString | text::wildcard; *, ?, retry pointers, case and C-string truncation | Production locale host |
| ApplyModifier | numeric::apply_modifier; all modifiers, units, false/no-op status, NaNs, operation order and trailing-only Strip | Production locale host |
| convertSeparators | numeric::convert_separators; thousands/decimal ambiguity, false partial mutation and locale fallback | Production decimal-separator host |
| SplitString | numeric::{split_string,split_string_shared}; suffix/infix scan and all output/source alias combinations | Production digit/case host |
| QuacksLikeADuck | numeric::quacks_like_a_duck; NaN initialization, ignored separator status, null output | ToCDouble underflow errno boundary host |
| ValueStringCompare | numeric::value_string_compare; unescape, prefix ordering, ignored numeric status, both modifiers, suffix fallback | Same locale/errno hosts |
| GetTrailingInt | text::trailing_int; reverse digit parsing and final base multiplication | wxUniChar narrow assertion host; signed overflow refused |
| GetIllegalFileNameWxChars | text::illegal_chars; exact fixed character list | None |
| ReplaceIllegalFileNameChars (std::string&, wxString&) | text::{replace_illegal_bytes,replace_illegal_wide}; explicit replacement, percent encoding, NUL and changed flag | None in algorithm |
| wxStringSplit | text::split; append to existing array, empty internal and trailing tokens | None |
| StripTrailingZeros | numeric::strip_trailing_zeros; unsigned not-found/wrap, allowed zero count | Decimal separator host |
| FormatDouble2Str | numeric::format_double; fixed/general branch, trim and exact numeric bytes | Reuses accepted fmt-compatible formatting host |
| FormatTrimmedDecimal | numeric::format_trimmed_decimal; precision, zeros and negative-zero removal | wx formatting/assert host |
| UIDouble2Str | accepted kicad_common::numeric_format::ui_double_to_string | Existing owner preserved; this bucket adds source-call cases |
| From_UTF8 (char*, std::string&) | escaping::{from_utf8,from_utf8_nullable}; UTF8/current/ISO fallback, explicit length, embedded NUL and null C pointer | Production current-encoding host |
| NormalizeFileUri | uri::normalize_file_uri; prefix assertion, colon removal, slash normalization | Reached assertion host |
| ConvertPathToFileUri | uri::path_to_file_uri; Linux and Windows bodies, PROJECT resolution and filesystem continuation | Real PROJECT construction blocked; recording host checks unavailable continuations |
| IsStackedPinSpecialChar, IsEscapeAt, FindUnescaped | pins::{special,escape_at,find_unescaped}; escaped special chars and first unescaped delimiter | None |
| ParseAlphaNumericPin | pins::parse_alpha_numeric; trailing digits, missing number and ignored ToLong status | Production digit/ToLong host |
| SplitStackedPinItems, UnescapeStackedPinItem | pins::{split_items,unescape_item}; commas, escape rules, empty tokens | None |
| EscapeStackedPinItem, SplitStackedPinDisplayItems | pins::{escape_item,display_items}; round-trip escapes and display splits | None |
| ExpandStackedPinNotation | pins::expand; brackets, validity pointer, ranges, prefixes, trimming and invalid-input fallback | 16,384 output limit; LONG_MAX loop increment refused |

Header defaults are exposed through explicit wrappers and exercised by the
`default-arguments` program. Windows-only URI and filename branches run through
recording hosts; they are not claimed as genuine Windows wx qualification.
Missing services return typed `Unported` at the actual call and preserve the
continuation in the library. The unit remains **partial**.

## Native boundary and conservation

The adapter calls unchanged pinned bodies. Filesystem probes run in a forked
request with a real temporary cwd containing `./file`, `./dir` and an absent
`./missing`. PROJECT resolver calls refuse at the dependency owner, with a real
linker wrapper; no private object state or fabricated constructor is used.
Scripted dates wrap only wxDateTime::GetTmNow, then execute the genuine
wxDateTime constructor and GetISO8601CurrentDateTime in UTC. The 3.2.4 target
header's primitive is checked independently; production system time remains an
explicit host. Dates are bounded to valid 1970..2099 civil fields.

Six original program IDs are retained in `port/controls/string-utilities.jsonl`:
`compare-seeded-0131`, `compare-seeded-0635`, `compare-edge-7-False`,
`compare-edge-7-True`, `purge-0-False`, `purge-1-False`. They reach signed overflow
or an invalid C pointer, and compare as exact refusals. `clock-host` and
`project-construction` stay separately blocked harness probes. No blocked row
is counted as a successful algorithm comparison. Resource limits are precise
input limits, not silently accepted reference outputs.

## Local evidence and hosted gate

Pre-review diagnostic replay covers 8,491 public programs, six retained refusal
fixtures, two blocked probes and 102 raw controls/recoveries: 8,601 requests,
8,531 exact results, 56 exact refusals, 12 declared host deferrals, two blocked,
zero failures. Native C++, Windows/Linux Rust and import-free wasm are checked
against the same complete request stream. Native source closure checks include
16 mutation controls, raw source/header SHA256s, library ordering and both
wrappers. The portable current-toolchain and exact 1.85.0 checks, formatting,
Clippy and focused tests are required before publication.

External diagnostic artifacts are under
`D:/agent-port-scratch/string-utilities-20261209/`. These local results do not
claim GCC13.3/glibc2.39/wx3.2.4 target qualification. The final reviewed commit's
combined hosted run, complete CTests, artifact provenance and current-target
merge-tree equality remain the merge gate. No golden is created.

## Independent review corrections

The frozen pre-correction review reproduced a full-capacity line-reader mismatch:
65,536 skipped one-byte reads require one more fgets to observe EOF. The bounded
loop now permits that final read, and four retained max-capacity byte programs
cover newline, CR, comment and NUL input. A 65,535-byte adjacent control also
passes. The PROJECT path continuation now performs the second source getter call
after the first result's emptiness check; recording-host assertions verify order.
No source-owned native code or older case identity changes in these corrections.

Independent review of frozen `b4d22f10d4d3654b5201afd26d9d77e35279d5f8`
covered every owned definition and the native/host/workflow integration.
The algorithm reviewer added 5,333 requests (5,324 exact results, eight exact
refusals, one declared Unicode-host deferral); the host reviewer added 506 exact
programs and the reduced EOF-boundary reproduction. Reports are external under
`D:/agent-port-scratch/string-utilities-review-algorithms-20261209/` and
`D:/agent-port-scratch/string-utilities-review-hosts-20261209/`. The small
corrections were tested by the coordinator; those reports retain their frozen
head binding and do not claim independent execution of the correction tree.

All 89 diagnostic native CTests pass. The accepted evaluator caller retains all
5,465 requests with 5,406 exact results and 59 exact refusals. The new closure
script explicitly identifies p035 so its workflow owns the script before the
shared cross-unit trigger glob is applied. Trigger/harness policy, batch source
step conservation, shared-oracle transport/planner checks and actionlint pass.
