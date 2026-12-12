#!/usr/bin/env python3
"""Plant nine functions and 20 callers in a copy of the benchmark checkout
(certified-answers test, tasks.md § C). The files are new; no existing file
changes. Writes REPO_COPY/../planted.json: each planted caller, its target and
the line that is the call.

usage: plant.py REPO_COPY
A caller's `how` says how the target's name reaches the call:
  written   the name is written at the call
  macro     the call is written in a macro body, or reached through one
  built     a macro joins pieces into the name; it is never written whole
  renamed   the call uses another name an import or a link gave the target
  unindexed the call is written in a file the index leaves out (over 2 MiB)"""
import json, os, sys
REPO = os.path.abspath(sys.argv[1])
FILES = {
 "library/alloc/src/cfprobe.rs": '''//! Planted for a search probe. Not part of rust-lang/rust.

pub fn cfprobe_alpha(n: usize) -> usize {
    n + 1
}

pub fn cfprobe_beta() -> usize {
    2
}

pub fn cfprobe_gamma() -> usize {
    3
}

pub fn cfprobe_delta() -> usize {
    4
}

pub fn cfprobe_epsilon() -> usize {
    5
}

pub fn cfprobe_zeta(n: usize) -> usize {
    n
}

#[unsafe(no_mangle)]
pub extern "C" fn cfprobe_eta() -> usize {
    7
}

pub fn cfprobe_theta() -> usize {
    8
}

pub fn cfprobe_iota() -> usize {
    9
}
''',
 "library/alloc/src/cfprobe_plain.rs": '''//! Planted for a search probe. Not part of rust-lang/rust.
use crate::cfprobe::cfprobe_alpha;

// cfprobe_iota is left without a caller on purpose.

pub fn cfsite_01() -> usize {
    cfprobe_alpha(1)
}

pub fn cfsite_03() -> usize {
    let add = |n: usize| cfprobe_alpha(n);
    add(3)
}

#[cfg(test)]
mod tests {
    #[test]
    fn cfsite_04() {
        assert_eq!(super::cfprobe_alpha(4), 5);
    }
}
''',
 "compiler/rustc_middle/src/cfprobe_far.rs": '''//! Planted for a search probe. Not part of rust-lang/rust.

pub fn cfsite_02() -> usize {
    alloc::cfprobe::cfprobe_alpha(2)
}
''',
 "library/core/src/cfprobe_macros.rs": '''//! Planted for a search probe. Not part of rust-lang/rust.
use alloc::cfprobe::cfprobe_beta;

pub fn cfsite_05() {
    assert!(cfprobe_beta() > 0);
}

pub fn cfsite_06() -> Vec<usize> {
    vec![cfprobe_beta(), 1]
}

pub fn cfsite_07() {
    println!("{}", cfprobe_beta());
}

macro_rules! cfwrap {
    ($f:ident) => {
        $f()
    };
}

pub fn cfsite_08() -> usize {
    cfwrap!(cfprobe_beta)
}
''',
 "compiler/rustc_span/src/cfprobe_rules.rs": '''//! Planted for a search probe. Not part of rust-lang/rust.

macro_rules! cfcall_gamma {
    () => {
        alloc::cfprobe::cfprobe_gamma()
    };
}

pub fn cfsite_10() -> usize {
    cfcall_gamma!()
}
''',
 "compiler/rustc_span/src/cfprobe_paste.rs": '''//! Planted for a search probe. Not part of rust-lang/rust.

macro_rules! cfpaste {
    ($k:ident) => {
        paste::paste! { [<cfprobe_ $k>]() }
    };
}

pub fn cfsite_11() -> usize {
    cfpaste!(delta)
}

pub fn cfsite_12() -> usize {
    concat_idents!(cfprobe_, delta)()
}

macro_rules! cfmeta {
    ($k:ident) => {
        ${concat(cfprobe_, $k)}()
    };
}

pub fn cfsite_13() -> usize {
    cfmeta!(delta)
}
''',
 "src/tools/clippy/clippy_utils/src/cfprobe_join.rs": '''//! Planted for a search probe. Not part of rust-lang/rust.

macro_rules! cfjoin {
    ($a:ident, $b:ident) => {
        paste::paste! { [<$a $b>]() }
    };
}

pub fn cfsite_14() -> usize {
    cfjoin!(cfprobe_, epsilon)
}

pub fn cfsite_15() -> usize {
    alloc::cfprobe::cfprobe_epsilon()
}
''',
 "library/std/src/cfprobe_alias.rs": '''//! Planted for a search probe. Not part of rust-lang/rust.
use alloc::cfprobe::cfprobe_zeta as cfz;

pub fn cfsite_16() -> usize {
    cfz(16)
}
''',
 "library/std/src/cfprobe_reexport.rs": '''//! Planted for a search probe. Not part of rust-lang/rust.
pub use alloc::cfprobe::cfprobe_zeta as cfzeta_public;
''',
 "src/tools/miri/src/cfprobe_user.rs": '''//! Planted for a search probe. Not part of rust-lang/rust.

pub fn cfsite_17() -> usize {
    std::cfprobe_reexport::cfzeta_public(17)
}
''',
 "library/std/src/cfprobe_ffi.rs": '''//! Planted for a search probe. Not part of rust-lang/rust.

unsafe extern "C" {
    #[link_name = "cfprobe_eta"]
    fn cf_eta_c() -> usize;
}

pub fn cfsite_18() -> usize {
    unsafe { cf_eta_c() }
}
''',
 "tests/run-make/cfprobe/caller.c": '''/* Planted for a search probe. Not part of rust-lang/rust. */
extern unsigned long cfprobe_eta(void);

unsigned long cfsite_19(void) {
    return cfprobe_eta();
}
''',
 "library/stdarch/crates/core_arch/src/cfprobe_big.rs": "//! Planted for a search probe. Not part of rust-lang/rust.\n"
   + "".join(f"pub const CF_PAD_{n:05d}: u32 = {n};\n" for n in range(70000))
   + "\npub fn cfsite_20() -> usize {\n    alloc::cfprobe::cfprobe_theta()\n}\n",
}
# (site, target, how, file, the text of the line that is the call)
SITES = [
 ("01", "cfprobe_alpha", "written", "library/alloc/src/cfprobe_plain.rs", "    cfprobe_alpha(1)"),
 ("02", "cfprobe_alpha", "written", "compiler/rustc_middle/src/cfprobe_far.rs", "    alloc::cfprobe::cfprobe_alpha(2)"),
 ("03", "cfprobe_alpha", "written", "library/alloc/src/cfprobe_plain.rs", "    let add = |n: usize| cfprobe_alpha(n);"),
 ("04", "cfprobe_alpha", "written", "library/alloc/src/cfprobe_plain.rs", "        assert_eq!(super::cfprobe_alpha(4), 5);"),
 ("05", "cfprobe_beta", "written", "library/core/src/cfprobe_macros.rs", "    assert!(cfprobe_beta() > 0);"),
 ("06", "cfprobe_beta", "written", "library/core/src/cfprobe_macros.rs", "    vec![cfprobe_beta(), 1]"),
 ("07", "cfprobe_beta", "written", "library/core/src/cfprobe_macros.rs", '    println!("{}", cfprobe_beta());'),
 ("08", "cfprobe_beta", "written", "library/core/src/cfprobe_macros.rs", "    cfwrap!(cfprobe_beta)"),
 ("09", "cfprobe_gamma", "macro", "compiler/rustc_span/src/cfprobe_rules.rs", "        alloc::cfprobe::cfprobe_gamma()"),
 ("10", "cfprobe_gamma", "macro", "compiler/rustc_span/src/cfprobe_rules.rs", "    cfcall_gamma!()"),
 ("11", "cfprobe_delta", "built", "compiler/rustc_span/src/cfprobe_paste.rs", "    cfpaste!(delta)"),
 ("12", "cfprobe_delta", "built", "compiler/rustc_span/src/cfprobe_paste.rs", "    concat_idents!(cfprobe_, delta)()"),
 ("13", "cfprobe_delta", "built", "compiler/rustc_span/src/cfprobe_paste.rs", "    cfmeta!(delta)"),
 ("14", "cfprobe_epsilon", "built", "src/tools/clippy/clippy_utils/src/cfprobe_join.rs", "    cfjoin!(cfprobe_, epsilon)"),
 ("15", "cfprobe_epsilon", "written", "src/tools/clippy/clippy_utils/src/cfprobe_join.rs", "    alloc::cfprobe::cfprobe_epsilon()"),
 ("16", "cfprobe_zeta", "renamed", "library/std/src/cfprobe_alias.rs", "    cfz(16)"),
 ("17", "cfprobe_zeta", "renamed", "src/tools/miri/src/cfprobe_user.rs", "    std::cfprobe_reexport::cfzeta_public(17)"),
 ("18", "cfprobe_eta", "renamed", "library/std/src/cfprobe_ffi.rs", "    unsafe { cf_eta_c() }"),
 ("19", "cfprobe_eta", "written", "tests/run-make/cfprobe/caller.c", "    return cfprobe_eta();"),
 ("20", "cfprobe_theta", "unindexed", "library/stdarch/crates/core_arch/src/cfprobe_big.rs", "    alloc::cfprobe::cfprobe_theta()"),
]
# Targets every caller of which writes the name, and the target with none: a
# card for each must be certified, or certification is empty.
MUST_CERTIFY = {"cfprobe_alpha": 4, "cfprobe_beta": 4, "cfprobe_iota": 0}
assert len(SITES) == 20
for path, text in FILES.items():
    full = os.path.join(REPO, path)
    assert not os.path.exists(full), f"{path} exists; plant a fresh copy"
    os.makedirs(os.path.dirname(full), exist_ok=True)
    open(full, "w").write(text)
sites = []
for site, target, how, path, call in SITES:
    lines = FILES[path].split("\n")
    at = [n + 1 for n, line in enumerate(lines) if line == call]
    assert len(at) == 1, (site, at)
    sites.append({"site": site, "target": target, "how": how, "path": path, "line": at[0]})
out = os.path.join(os.path.dirname(REPO), "planted.json")
json.dump({"repo": REPO, "targets": sorted({s["target"] for s in sites} | set(MUST_CERTIFY)),
           "must_certify": MUST_CERTIFY, "sites": sites}, open(out, "w"), indent=1)
print(f"planted {len(FILES)} files and {len(sites)} callers; wrote {out}")
