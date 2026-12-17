//! Implementation of `symb check <dir>` — the CI stress-test suite.

use crate::run::run_once;
use crate::scenario::load;
use anyhow::{Result, bail};
use std::path::Path;

/// Run all `*.toml` scenarios in `dir`, verify expectations, return failures.
pub fn cmd_check(dir: &Path, seed: u64) -> Result<()> {
    let mut failures: Vec<String> = Vec::new();
    let mut passed = 0usize;
    let mut total = 0usize;

    let entries: Vec<_> = {
        let mut v: Vec<_> = std::fs::read_dir(dir)
            .map_err(|e| anyhow::anyhow!("cannot read dir {}: {e}", dir.display()))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map(|x| x == "toml").unwrap_or(false))
            .collect();
        v.sort_by_key(|e| e.path());
        v
    };

    if entries.is_empty() {
        eprintln!("warning: no *.toml files found in {}", dir.display());
        return Ok(());
    }

    for entry in &entries {
        let path = entry.path();
        let scenario = match load(&path) {
            Ok(s) => s,
            Err(e) => {
                failures.push(format!("[{}] LOAD ERROR: {e}", path.display()));
                total += 1;
                continue;
            }
        };

        let out = match run_once(&scenario, seed, None) {
            Ok(o) => o,
            Err(e) => {
                failures.push(format!("[{}] RUN ERROR: {e}", scenario.name));
                total += 1;
                continue;
            }
        };

        total += 1;
        let s = &out.summary;
        let expect = &scenario.expect;
        let mut ok = true;

        // Check each threshold (using Option::filter to collapse condition into the binding).
        if let Some(le) = expect
            .max_balance_ratio_le
            .filter(|&le| s.max_balance_ratio > le + 1e-9)
        {
            failures.push(format!(
                "[{}] max_balance_ratio={:.6} > {le}",
                scenario.name, s.max_balance_ratio
            ));
            ok = false;
        }
        if let Some(ge) = expect
            .rejected_transfers_ge
            .filter(|&ge| s.rejected_transfers < ge)
        {
            failures.push(format!(
                "[{}] rejected_transfers={} < {ge}",
                scenario.name, s.rejected_transfers
            ));
            ok = false;
        }
        if let Some(le) = expect
            .gini_consumption_le
            .filter(|&le| s.gini_consumption > le + 1e-9)
        {
            failures.push(format!(
                "[{}] gini_consumption={:.6} > {le}",
                scenario.name, s.gini_consumption
            ));
            ok = false;
        }
        if let Some(le) = expect.slot_max_wait_le.filter(|&le| s.slot_max_wait > le) {
            failures.push(format!(
                "[{}] slot_max_wait={} > {le}",
                scenario.name, s.slot_max_wait
            ));
            ok = false;
        }

        if ok {
            passed += 1;
            println!(
                "  PASS  {}  (rejected_transfers={}, max_balance_ratio={:.6}, gini={:.6}, slot_max_wait={})",
                scenario.name,
                s.rejected_transfers,
                s.max_balance_ratio,
                s.gini_consumption,
                s.slot_max_wait,
            );
        } else {
            println!("  FAIL  {}", scenario.name);
        }
    }

    println!("\n{passed}/{total} scenarios passed.");

    if !failures.is_empty() {
        eprintln!("\nFailures:");
        for f in &failures {
            eprintln!("  {f}");
        }
        bail!("{} scenario(s) failed", failures.len());
    }

    Ok(())
}
