# EscapedUTF8 encodes the original instead of its normalized copy

Pin: `4cf939778df04d2b747bb2c4714fc5014a7565c7`.

Location: common/string_utils.cpp:617:655. Trigger: a string containing CR or LF. The body replaces newlines in local tmp, but calls aString.utf8_str() instead. Reproduction: escaped_utf8 on [120,13,10,121] returns quoted bytes retaining 13,10. Confirmed by genuine pinned C++ in the public corpus and the unchanged source. Rust preserves the observed result; no comparison exemption.

Local reference-defect record only; nothing submitted upstream.
