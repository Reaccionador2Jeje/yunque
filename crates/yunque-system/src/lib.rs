//! Portable host information collected through the Rust standard library.

/// Basic information about the host running YUNQUE.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemInfo {
    pub operating_system: &'static str,
    pub architecture: &'static str,
    pub logical_cpus: Option<usize>,
}

impl SystemInfo {
    /// Collect basic host information without requiring elevated privileges.
    pub fn collect() -> Self {
        Self {
            operating_system: std::env::consts::OS,
            architecture: std::env::consts::ARCH,
            logical_cpus: std::thread::available_parallelism()
                .ok()
                .map(std::num::NonZeroUsize::get),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_platform_information() {
        let info = SystemInfo::collect();
        assert!(!info.operating_system.is_empty());
        assert!(!info.architecture.is_empty());
        assert!(info.logical_cpus.unwrap_or(0) > 0);
    }
}
