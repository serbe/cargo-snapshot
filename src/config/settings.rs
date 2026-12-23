use std::path::PathBuf;

use crate::cli::args::Args;

#[derive(Clone, Debug, Default)]
pub(crate) struct Config {
    pub output_path: PathBuf,
    pub readme: bool,
    pub no_comments: bool,
}

impl Config {
    pub(crate) fn new(args: &Args) -> Self {
        Self {
            output_path: args.output_path(),
            readme: args.readme,
            no_comments: args.no_comments,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use clap::Parser;

    use super::Config;
    use crate::cli::args::Args;

    #[test]
    fn copies_snapshot_options_from_cli_arguments() {
        let args = Args::parse_from([
            "cargo-snapshot",
            "--output",
            "custom.md",
            "--readme",
            "--no-comments",
        ]);

        let config = Config::new(&args);

        assert_eq!(config.output_path, Path::new("custom.md"));
        assert!(config.readme);
        assert!(config.no_comments);
    }

    #[test]
    fn uses_default_output_and_disabled_options() {
        let args = Args::parse_from(["cargo-snapshot"]);

        let config = Config::new(&args);

        assert_eq!(config.output_path, Path::new("snapshot.md"));
        assert!(!config.readme);
        assert!(!config.no_comments);
    }
}
