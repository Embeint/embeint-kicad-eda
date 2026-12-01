// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright The KiCad Developers, see AUTHORS.txt for contributors.
//! `include/config_map.h`: `UTIL::CFG_MAP`, a table from native values (usually enums) to the
//! values written to a config file or used as a selection index. The first entry is the default
//! when a lookup finds no match.

use crate::{Error, Result};

/// `long`, 64-bit on the LP64 oracle.
pub type Long = i64;

/// `template<typename T> using CFG_MAP = std::vector<std::pair<T, long>>`.
pub type CfgMap<T> = [(T, Long)];

const EMPTY_MAP: Error = Error::Undefined {
    operation: "UTIL config map aMap[0] of an empty map",
};

/// `template<typename MAP> static long GetConfigForVal( const MAP& aMap, CFG_NATIVE_VAL<MAP>
/// aVal )`: the config value of the first entry whose native value equals `val`, else the
/// first entry's. `aMap[0]` of an empty vector is undefined and refused.
pub fn get_config_for_val<T: PartialEq>(map: &CfgMap<T>, val: &T) -> Result<Long> {
    // default is first entry
    let mut conf = map.first().ok_or(EMPTY_MAP)?.1;
    for mapping in map {
        if mapping.0 == *val {
            conf = mapping.1;
            break;
        }
    }
    Ok(conf)
}

/// `template<typename MAP> static CFG_NATIVE_VAL<MAP> GetValFromConfig( const MAP& aMap, long
/// aConf )`: the native value of the first entry whose config value equals `conf`, else the
/// first entry's. `aMap[0]` of an empty vector is undefined and refused.
pub fn get_val_from_config<T: Clone>(map: &CfgMap<T>, conf: Long) -> Result<T> {
    // default is first entry
    let mut val = &map.first().ok_or(EMPTY_MAP)?.0;
    for mapping in map {
        if mapping.1 == conf {
            val = &mapping.0;
            break;
        }
    }
    Ok(val.clone())
}
