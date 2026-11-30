# kicad-kiplatform-policy-header-shim

Native JSONL adapter for unit `libs.kiplatform.include.kiplatform.application.thin.replacement.p001`:
the header `libs/kiplatform/include/kiplatform/policy.h` at KiCad pin
`4cf939778df04d2b747bb2c4714fc5014a7565c7`, ported in `rust/kicad-kiplatform/src/policy.rs`.

The C++ side is `port/oracle/shims/kiplatform_policy_header_p001.cpp`, which includes the
pinned header unchanged and instantiates its inline template `GetPolicyEnum<T>` over the genuine
Unix `GetPolicyEnumUInt` (`libs/kiplatform/os/unix/policy.cpp`, compiled unchanged into the
oracle for `libs.kiplatform.os.unix.application.thin.replacement.p001`). That body never has a
value, so the template's cast branch is observed through
`port/oracle/reference/kiplatform_policy_header_probe.cpp`, which compiles the same pinned
header text with `namespace KIPLATFORM` renamed and a recording `GetPolicyEnumUInt` body that
returns a chosen value. The probe defines no genuine `KIPLATFORM` symbol (the live workflow
checks its object with `nm`).

## Owned behaviour

| Upstream | Rust | Compared by |
| --- | --- | --- |
| `enum class PBOOL { ENABLED, DISABLED, NOT_CONFIGURED }` | `policy::PBool` (`#[repr(i32)]`, 0, 1, 2) | `constants` |
| `template <typename T> std::optional<T> GetPolicyEnum( const wxString& )` | `policy::get_policy_enum::<T, P>` over the host `PolicyPlatform`, the cast as `policy::FromPolicyUInt` | `get_policy_enum` (genuine Unix body), `get_policy_enum_probe` (probe) |
| `PBOOL GetPolicyBool( const wxString& )`, `std::optional<std::uint32_t> GetPolicyEnumUInt( const wxString& )` | `PolicyPlatform`; `UnixPolicy` calls the accepted Unix bodies | owned and compared by `libs.kiplatform.os.unix.application.thin.replacement.p001` |

`GetPolicyEnum<T>` is a template, so it is compared for each `T` the corpus names: `uint32_t`,
`int32_t`, `uint16_t`, `int16_t`, `uint8_t`, `int8_t`, `uint64_t`, `int64_t`, `bool`,
`POLICY_CURL_SSL_REVOKE` (`include/policy_keys.h`, the one type KiCad instantiates it with,
co-ported as `policy::PolicyCurlSslRevoke`) and `INT8_ENUM`, an adapter-local
`enum class : std::int8_t` (`host::Int8Enum`). `static_cast` from `std::uint32_t` is defined
for every value of each of them: modulo 2^N for an integral type (C++20), `!= 0` for `bool`,
and via the fixed underlying type for an enumeration. An enumeration without a fixed
underlying type is not offered, because the cast of a value outside its range is undefined.

## Operations

- `{"op":"constants"}`: `{"pbool": [[name, value], ...]}`, enumerators in declaration order.
- `{"op":"get_policy_enum","type":T,"key":U}`: the genuine template over the Unix body;
  `{"key_length": n, "value": null}`.
- `{"op":"get_policy_enum_probe","type":T,"key":U,"stored":S}`: the probe, whose
  `GetPolicyEnumUInt` returns `S` (a `std::uint32_t`, or `null` for `std::nullopt`);
  `{"calls": 1, "key": U, "value": V}` with the key the body received and `V` the result:
  `null`, a boolean, or the integer (an enumeration as its underlying integer).

`U` is a `wxString` as its signed 32-bit `wchar_t` units (the pinned wxGTK build), at most
4096. Integers outside the field's type, non-integer numbers and non-numbers are
`integer out of range: <field>`; `-0` is an accepted zero (nlohmann stores it as a signed zero).

## Refusals

Validation order: `op` (`expected string: op`, then `unknown operation`); exact keys
(`unexpected or missing field`); `type` (`expected string: type`, then `unknown type`); `key`;
`stored`. The 100 controls in `port/oracle/fixtures/kiplatform-policy-header-p001-controls.jsonl`
are replayed on both programs by `port/oracle/test_kiplatform_policy_header_p001_inputs.py`
(also a ctest of the oracle build), each followed by a successful request. They are not
reference results and none is an undefined C++ evaluation: the header has no undefined input
for these types. They are harness limits that both adapters enforce identically: malformed
requests, a key longer than the adapters' 4096-unit resource bound (the C++ header has no such
limit; the Unix callee ignores the key), and type names outside the adapters' eleven-type
schema (`float`, `double`, `char`, `PBOOL` and others name valid C++ instantiations that this
corpus does not select).

## Corpus

`generate_cases.py` writes 419 fixed-seed public cases (`--check` verifies them): the
constants; every type with the three `include/policy_keys.h` keys and empty, NUL, surrogate,
beyond-Unicode, int32-limit, non-BMP and 4096-unit keys through the genuine Unix body; every
type with every truncation and sign boundary of the 8-, 16- and 32-bit targets and no value
through the probe; and 64 splitmix64 requests (seed `0x706F6C6963794844`). No case defers.
