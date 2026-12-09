#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail

# Explicit install requests upgrade these already-installed runtime packages.
# Merely installing the oracle's development dependencies leaves sufficiently
# recent transitive packages at their runner-image versions. PR166 observed
# different bytes for these six libraries across the same Ubuntu workflow run.
# Keep the producer and every consumer on the repository's current candidates;
# shared_oracle.py still refuses any remaining runtime byte difference.
# Genuine BBOX_3D and RAY public types require the GPL-compatible GLM headers.
sudo apt-get -o Acquire::Retries=5 install -y --no-install-recommends \
    libglm-dev libexpat1 libgssapi-krb5-2 libk5crypto3 libkrb5-3 libkrb5support0 libssh-4
