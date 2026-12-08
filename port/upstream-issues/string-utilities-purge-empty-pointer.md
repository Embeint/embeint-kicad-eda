# StrPurge forms a before-start pointer on an empty allocation

Pin: `4cf939778df04d2b747bb2c4714fc5014a7565c7`.

Location: common/string_utils.cpp:878. Trigger: a non-null empty C string at allocation offset zero. text+strlen(text)-1 is before its array. Reproduction: purge on buffer [0], offset0. Confirmed by source inspection; both runners return a precise refusal. Empty strings at an interior allocation offset remain allowed and are checked independently. No golden or successful result is manufactured.

Local reference-defect record only; nothing submitted upstream.
