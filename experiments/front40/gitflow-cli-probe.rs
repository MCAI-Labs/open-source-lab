// SPDX-License-Identifier: MIT
// Append to apps/cli/src/main.rs in the isolated source tree.
#[cfg(test)]
mod mcai_front40_cli {
    use super::Cli;
    use clap::{Parser, error::ErrorKind};

    #[test]
    fn os009_recommend_requires_input() {
        let result = Cli::try_parse_from(["rgf", "workflow", "recommend"]);
        let Err(error) = result else {
            panic!("expected missing --input to be rejected");
        };
        println!("missing --input: {:?}", error.kind());
        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }
}
