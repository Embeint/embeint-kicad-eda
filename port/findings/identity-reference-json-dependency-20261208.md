# Identity reference JSON usage dependency

Hosted target job `kiplatform-sysinfo-live`, run 47816780723/job 146620860048 at PR187 head `1d96bda6f25384cd8774f3e6bcf8aaa9e0d98c17`, fails compiling unchanged pinned `common/diff_merge/identity_reconciler.cpp`: `include/kiid.h:27: fatal error: nlohmann/json_fwd.hpp: No such file or directory`.

The identity-reference target declared only kimath. Its public header includes kiid.h, whose JSON forward declarations require the pinned nlohmann_json target. An ambient system installation made the old diagnostic host build pass and masked the missing usage dependency. The hosted target has no such include path, and the archived failed compile database independently reproduces the missing requirement.

The correction links identity-reference PUBLIC to the genuine pinned nlohmann_json interface target. That supplies the pinned include directory and JSON_HAS_FILESYSTEM=0 definition to the source and consumers. It changes no pinned file, portable body, adapter, corpus, runtime wrapper or comparison gate; no runner package workaround or global include path is added.

The identity closure checker now requires both usage requirements on its unique source compilation. Two removal mutations supplement the eight existing source/owner/link controls. The new checker rejects the original hosted compilation row before any link check, so the missing dependency remains detectable even on hosts with globally installed JSON headers.

Original component/source review and diagnostic artifacts remain unchanged and historical. Fresh correction validation and publication bindings are retained externally under D:/agent-port-scratch/identity187-json-dependency-20261208. Final-head target CI and a fresh independent narrow recheck remain acceptance gates; the unit stays partial without a golden. Standard allocation/node traces and other FP environments remain unqualified.
