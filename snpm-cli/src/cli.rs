use crate::commands;
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "snpm",
    about = "speedy node package manager",
    version,
    color = clap::ColorChoice::Auto
)]
pub struct Cli {
    #[arg(long = "frozen-lockfile", global = true, conflicts_with_all = ["no_frozen_lockfile", "prefer_frozen_lockfile"])]
    pub frozen_lockfile: bool,

    #[arg(
        long = "no-frozen-lockfile",
        global = true,
        conflicts_with_all = ["frozen_lockfile", "prefer_frozen_lockfile"]
    )]
    pub no_frozen_lockfile: bool,

    #[arg(
        long = "prefer-frozen-lockfile",
        global = true,
        conflicts_with_all = ["frozen_lockfile", "no_frozen_lockfile"]
    )]
    pub prefer_frozen_lockfile: bool,

    #[arg(short = 'v', long = "verbose", global = true)]
    pub verbose: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Install dependencies for a project or workspace
    Install(commands::install::InstallArgs),
    /// Clean, reproducible install from the lockfile (like `npm ci`)
    Ci(commands::ci::CiArgs),
    /// Add packages to dependencies (or devDependencies with -D)
    Add(commands::add::AddArgs),
    /// Remove packages from dependencies
    Remove(commands::remove::RemoveArgs),
    /// Run a package.json script
    Run(commands::run::RunArgs),
    /// Execute a command with node_modules/.bin in PATH
    Exec(commands::exec::ExecArgs),
    /// Create a new package.json
    Init(commands::init::InitArgs),
    /// Download and run a package without installing
    Dlx(commands::dlx::DlxArgs),
    /// Upgrade dependencies and refresh the lockfile
    #[command(visible_alias = "update")]
    Upgrade(commands::upgrade::UpgradeArgs),
    /// Check for outdated dependencies
    Outdated(commands::outdated::OutdatedArgs),
    /// List licenses of installed packages
    Licenses(commands::licenses::LicensesArgs),
    /// Link a package globally or into the current project
    Link(commands::link::LinkArgs),
    /// List installed packages
    List(commands::list::ListArgs),
    /// Authenticate with a registry
    Login(commands::login::LoginArgs),
    /// Remove stored registry credentials
    Logout(commands::logout::LogoutArgs),
    /// Show the resolved configuration
    Config(commands::config::ConfigArgs),
    /// Create a tarball from the current package
    Pack(commands::pack::PackArgs),
    /// Publish a package to the registry
    Publish(commands::publish::PublishArgs),
    /// Rebuild native modules
    Rebuild(commands::rebuild::RebuildArgs),
    /// Patch packages to fix bugs or customize behavior
    Patch(commands::patch::PatchArgs),
    /// Remove cached packages and metadata to free disk space
    Clean(commands::clean::CleanArgs),
    /// Scan dependencies for security vulnerabilities
    Audit(commands::audit::AuditArgs),
    /// Explain why a dependency is installed
    Why(commands::why::WhyArgs),
    /// Manage the package store
    Store(commands::store::StoreArgs),
    /// Remove a linked package
    Unlink(commands::unlink::UnlinkArgs),
    /// Install, switch, and manage Node.js versions (nvm-style)
    Node(commands::node::NodeArgs),

    /// Generate shell completions
    #[command(hide = true)]
    Completions(commands::completions::CompletionsArgs),

    /// Run a package.json script by name (fallback for unknown subcommands)
    #[command(external_subcommand)]
    Script(Vec<String>),
}

#[cfg(test)]
mod tests {
    use super::{Cli, Command};
    use clap::Parser;

    #[test]
    fn parses_global_frozen_lockfile_before_subcommand() {
        let cli = Cli::try_parse_from(["snpm", "--frozen-lockfile", "install"]).unwrap();

        assert!(cli.frozen_lockfile);
        assert!(!cli.no_frozen_lockfile);
        assert!(!cli.prefer_frozen_lockfile);
        match cli.command {
            Command::Install(args) => {
                assert!(args.frozen_lockfile);
                assert!(!args.no_frozen_lockfile);
                assert!(!args.prefer_frozen_lockfile);
                assert!(!args.fix_lockfile);
            }
            other => panic!("expected install command, got {other:?}"),
        }
    }

    #[test]
    fn parses_pnpm_install_flag_names() {
        for arg in ["--prod", "-P", "--production"] {
            let cli = Cli::try_parse_from(["snpm", "install", arg]).unwrap();
            match cli.command {
                Command::Install(args) => assert!(args.production, "{arg}"),
                other => panic!("expected install command, got {other:?}"),
            }
        }

        let cli = Cli::try_parse_from(["snpm", "install", "--ignore-scripts"]).unwrap();
        match cli.command {
            Command::Install(args) => assert!(args.ignore_scripts),
            other => panic!("expected install command, got {other:?}"),
        }

        let cli = Cli::try_parse_from(["snpm", "install", "--shamefully-hoist"]).unwrap();
        match cli.command {
            Command::Install(args) => assert!(args.shamefully_hoist),
            other => panic!("expected install command, got {other:?}"),
        }
    }

    #[test]
    fn ci_accepts_ignore_scripts() {
        let cli = Cli::try_parse_from(["snpm", "ci", "--ignore-scripts"]).unwrap();
        match cli.command {
            Command::Ci(args) => assert!(args.ignore_scripts),
            other => panic!("expected ci command, got {other:?}"),
        }
    }

    #[test]
    fn parses_install_offline_flags() {
        let cli = Cli::try_parse_from(["snpm", "install", "--offline"]).unwrap();
        match cli.command {
            Command::Install(args) => {
                assert!(args.offline);
                assert!(!args.prefer_offline);
            }
            other => panic!("expected install command, got {other:?}"),
        }

        let cli = Cli::try_parse_from(["snpm", "install", "--prefer-offline"]).unwrap();
        match cli.command {
            Command::Install(args) => {
                assert!(!args.offline);
                assert!(args.prefer_offline);
            }
            other => panic!("expected install command, got {other:?}"),
        }
    }

    #[test]
    fn install_rejects_both_offline_flags_together() {
        assert!(Cli::try_parse_from(["snpm", "install", "--offline", "--prefer-offline"]).is_err());
    }

    #[test]
    fn parses_ci_offline_flag() {
        let cli = Cli::try_parse_from(["snpm", "ci", "--offline"]).unwrap();
        match cli.command {
            Command::Ci(args) => assert!(args.offline),
            other => panic!("expected ci command, got {other:?}"),
        }
    }

    #[test]
    fn parses_install_specific_fix_lockfile_after_subcommand() {
        let cli = Cli::try_parse_from(["snpm", "install", "--fix-lockfile"]).unwrap();

        assert!(!cli.frozen_lockfile);
        assert!(!cli.no_frozen_lockfile);
        assert!(!cli.prefer_frozen_lockfile);
        match cli.command {
            Command::Install(args) => {
                assert!(!args.frozen_lockfile);
                assert!(!args.no_frozen_lockfile);
                assert!(!args.prefer_frozen_lockfile);
                assert!(args.fix_lockfile);
            }
            other => panic!("expected install command, got {other:?}"),
        }
    }

    #[test]
    fn parses_node_install_with_default_flag() {
        let cli = Cli::try_parse_from(["snpm", "node", "install", "20.10.0", "--default"]).unwrap();
        match cli.command {
            Command::Node(args) => match args.command {
                crate::commands::node::NodeCommand::Install(install) => {
                    assert_eq!(install.version.as_deref(), Some("20.10.0"));
                    assert!(install.set_default);
                    assert!(!install.lts);
                }
                other => panic!("expected install subcommand, got {other:?}"),
            },
            other => panic!("expected node command, got {other:?}"),
        }
    }

    #[test]
    fn node_exec_keeps_hyphenated_trailing_args() {
        let cli = Cli::try_parse_from([
            "snpm",
            "node",
            "exec",
            "lts",
            "node",
            "-e",
            "console.log(1)",
        ])
        .unwrap();
        match cli.command {
            Command::Node(args) => match args.command {
                crate::commands::node::NodeCommand::Exec(exec) => {
                    assert_eq!(exec.version, "lts");
                    assert_eq!(exec.command.as_deref(), Some("node"));
                    assert_eq!(exec.args, vec!["-e".to_string(), "console.log(1)".into()]);
                }
                other => panic!("expected exec subcommand, got {other:?}"),
            },
            other => panic!("expected node command, got {other:?}"),
        }
    }

    #[test]
    fn node_ls_remote_alias_is_accepted() {
        let cli =
            Cli::try_parse_from(["snpm", "node", "ls-remote", "--lts", "--limit", "5"]).unwrap();
        match cli.command {
            Command::Node(args) => match args.command {
                crate::commands::node::NodeCommand::ListRemote(args) => {
                    assert!(args.lts);
                    assert_eq!(args.limit, 5);
                }
                other => panic!("expected list-remote subcommand, got {other:?}"),
            },
            other => panic!("expected node command, got {other:?}"),
        }
    }
}
