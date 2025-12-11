#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use num_cpus;

// Thread resolution helper for `--threads auto`.
// - Uses physical cores minus one to avoid oversubscription (never below 1).
// - Caps by number of files to avoid idle pools on tiny inputs.
// - Always returns at least 1.
pub fn resolve_Thread_Count(mode: &str, file_Count: usize) -> usize {
    if mode.eq_ignore_ascii_case("auto") {
        let physical = num_cpus::get_physical().max(1);
        let physical_minus_one = physical.saturating_sub(1).max(1);
        let limit = file_Count.max(1);
        let final_Threads = physical_minus_one.min(limit);
        return final_Threads.max(1);
    }

    match mode.parse::<usize>() {
        Ok(val) if val > 0 => val,
        _ => 1,
    }
}
