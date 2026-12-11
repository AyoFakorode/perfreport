use sysinfo::{Disks, System};

const GB: f64 = 1024.0 * 1024.0 * 1024.0;

struct Findings {
    mem_load: u64,
    disk_used_pct: f64,
}

fn compute_score(f: &Findings) -> i32 {
    let mut score: i32 = 100;
    if f.mem_load > 85 {
        score -= 25;
    } else if f.mem_load > 70 {
        score -= 10;
    }
    if f.disk_used_pct > 90.0 {
        score -= 25;
    } else if f.disk_used_pct > 75.0 {
        score -= 10;
    }
    if score < 0 {
        score = 0;
    }
    score
}

fn rating(score: i32) -> &'static str {
    if score >= 85 {
        "GOOD"
    } else if score >= 60 {
        "FAIR"
    } else {
        "POOR"
    }
}

fn main() {
    println!("==== PerfReport (Rust) ====");

    let sys = System::new_all();
    println!("Logical processors : {}", sys.cpus().len());

    let total = sys.total_memory();
    let used = sys.used_memory().min(total);
    let mem_load = if total == 0 {
        0
    } else {
        (used as f64 / total as f64 * 100.0) as u64
    };
    println!("Memory total (GB)  : {:.2}", total as f64 / GB);
    println!("Memory free  (GB)  : {:.2}", (total - used) as f64 / GB);
    println!("Memory in use (%)  : {mem_load}");
    println!("Uptime (minutes)   : {}", System::uptime() / 60);

    let disks = Disks::new_with_refreshed_list();
    let mut disk_used_pct = 0.0;
    if let Some(disk) = disks.list().first() {
        let total = disk.total_space();
        let free = disk.available_space().min(total);
        if total > 0 {
            disk_used_pct = 100.0 * (total - free) as f64 / total as f64;
        }
        println!("Disk total (GB)    : {:.2}", total as f64 / GB);
        println!("Disk free  (GB)    : {:.2}", free as f64 / GB);
        println!("Disk used  (%)     : {disk_used_pct:.2}");
    } else {
        println!("Disk usage         : unavailable");
    }

    let findings = Findings {
        mem_load,
        disk_used_pct,
    };
    let score = compute_score(&findings);
    println!("Efficiency score   : {} / 100 ({})", score, rating(score));
    println!("Done.");
}

#[cfg(test)]
mod tests {
    use super::{compute_score, rating, Findings};

    #[test]
    fn usage_at_lower_thresholds_has_no_penalty() {
        assert_eq!(
            compute_score(&Findings {
                mem_load: 70,
                disk_used_pct: 75.0
            }),
            100
        );
    }

    #[test]
    fn moderate_memory_and_disk_penalties_combine() {
        assert_eq!(
            compute_score(&Findings {
                mem_load: 85,
                disk_used_pct: 90.0
            }),
            80
        );
    }

    #[test]
    fn high_memory_and_disk_penalties_combine() {
        assert_eq!(
            compute_score(&Findings {
                mem_load: 86,
                disk_used_pct: 90.01
            }),
            50
        );
    }

    #[test]
    fn rating_uses_the_original_cutoffs() {
        assert_eq!(rating(85), "GOOD");
        assert_eq!(rating(84), "FAIR");
        assert_eq!(rating(60), "FAIR");
        assert_eq!(rating(59), "POOR");
    }
}
