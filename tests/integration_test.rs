//! All integration tests are skipped by default (using the `ignore` attribute)
//! since performing builds is slow. To run them use: `cargo test -- --ignored`.

// Required due to: https://github.com/rust-lang/rust/issues/95513
#![allow(unused_crate_dependencies)]

use indoc::indoc;
use libcnb_test::{
    BuildConfig, ContainerConfig, PackResult, TestRunner, assert_contains, assert_empty,
};
use std::path::Path;

const BUILDER: &str = "heroku/builder:26";

fn default_build_config(fixture_path: impl AsRef<Path>) -> BuildConfig {
    let mut config = BuildConfig::new(BUILDER, fixture_path);

    // `heroku/builder:26` is multi-arch, so the buildpack must be compiled for the host's arch.
    let target_triple = if cfg!(target_arch = "aarch64") {
        "aarch64-unknown-linux-musl"
    } else {
        "x86_64-unknown-linux-musl"
    };
    config.target_triple(target_triple);
    config
}

#[test]
#[ignore = "integration test"]
fn test_web_and_worker_procfile() {
    TestRunner::default().build(
        default_build_config("tests/fixtures/web_and_worker_procfile"),
        |context| {
            assert_contains!(
                context.pack_stdout,
                indoc! {"
                    ## Procfile Buildpack

                    - Processes from `Procfile`
                      - web: `echo 'this is the web process!'`
                      - worker: `echo 'this is the worker process!'`
                    - Done (finished in < 0.1s)
                "}
            );

            // When there is a web process type, it should be made the default even if there
            // are multiple process types declared.
            assert_contains!(context.pack_stdout, "Setting default process type 'web'");
            context.start_container(ContainerConfig::new(), |container| {
                let log_output = container.logs_wait();
                assert_eq!(log_output.stdout, "this is the web process!\n");
            });

            context.start_container(ContainerConfig::new().entrypoint("worker"), |container| {
                let log_output = container.logs_wait();
                assert_eq!(log_output.stdout, "this is the worker process!\n");
            });
        },
    );
}

#[test]
#[ignore = "integration test"]
fn test_worker_only_procfile() {
    TestRunner::default().build(
        default_build_config("tests/fixtures/worker_only_procfile"),
        |context| {
            assert_contains!(
                context.pack_stdout,
                indoc! {"
                    ## Procfile Buildpack

                    - Processes from `Procfile`
                      - worker: `echo 'this is the worker process!'`
                    - Done (finished in < 0.1s)
                "}
            );

            // When there is only one process type, it should be made the default process
            // type even when it doesn't have the name "web".
            assert_contains!(context.pack_stdout, "Setting default process type 'worker'");
            context.start_container(ContainerConfig::new(), |container| {
                let log_output = container.logs_wait();
                assert_eq!(log_output.stdout, "this is the worker process!\n");
            });
        },
    );
}

#[test]
#[ignore = "integration test"]
fn test_multiple_non_web_procfile() {
    TestRunner::default().build(
        default_build_config("tests/fixtures/multiple_non_web_procfile"),
        |context| {
            assert_contains!(
                context.pack_stdout,
                indoc! {"
                    ## Procfile Buildpack

                    - Processes from `Procfile`
                      - worker: `echo 'this is the worker process!'`
                      - console: `echo 'this is the console process!'`
                    - Done (finished in < 0.1s)
                "}
            );

            // When there are multiple process types, and none of them has name "web",
            // then none of them should be set as the default process type.
            assert_contains!(context.pack_stdout, "no default process type");
            context.start_container(ContainerConfig::new(), |container| {
                let log_output = container.logs_wait();
                assert_contains!(
                    log_output.stdout,
                    "when there is no default process a command is required"
                );
            });

            context.start_container(ContainerConfig::new().entrypoint("worker"), |container| {
                let log_output = container.logs_wait();
                assert_eq!(log_output.stdout, "this is the worker process!\n");
            });

            context.start_container(ContainerConfig::new().entrypoint("console"), |container| {
                let log_output = container.logs_wait();
                assert_eq!(log_output.stdout, "this is the console process!\n");
            });
        },
    );
}

#[test]
#[ignore = "integration test"]
// Tests use of compound bash commands, both quote styles, nested quoting and variable interpolation.
fn test_complex_command_procfile() {
    TestRunner::default().build(
        default_build_config("tests/fixtures/complex_command_procfile"),
        |context| {
            context.start_container(ContainerConfig::new().env("PORT", "12345"), |container| {
                let log_output = container.logs_wait();
                assert_eq!(
                    log_output.stdout,
                    "this is the \"web\" process!\n\"PORT\" is set to: '12345'\n"
                );
            });
        },
    );
}

#[test]
#[ignore = "integration test"]
// Tests a Procfile that happens to not be valid YAML, but is still valid according
// to the supported Procfile syntax.
fn test_not_yaml_procfile() {
    TestRunner::default().build(
        default_build_config("tests/fixtures/not_yaml_procfile"),
        |context| {
            assert_contains!(
                context.pack_stdout,
                indoc! {"
                    ## Procfile Buildpack

                    - Processes from `Procfile`
                      - WARNING: Procfile key `   web` has been corrected to `web`. Please update your Procfile.
                      - web: `echo foo: bar   `
                    - Done (finished in < 0.1s)
                "}
            );
            assert_contains!(context.pack_stdout, "Setting default process type 'web'");
            context.start_container(ContainerConfig::new(), |container| {
                let log_output = container.logs_wait();
                assert_eq!(log_output.stdout, "foo: bar\n");
            });
        },
    );
}

#[test]
#[ignore = "integration test"]
fn test_empty_procfile() {
    TestRunner::default().build(
        default_build_config("tests/fixtures/empty_procfile"),
        |context| {
            assert_contains!(
                context.pack_stdout,
                indoc! {"
                    ## Procfile Buildpack

                    - Processes from `Procfile`
                      - WARNING: Empty file, no processes defined
                    - Done (finished in < 0.1s)
                "}
            );
            assert_contains!(context.pack_stdout, "no default process type");
        },
    );
}

#[test]
#[ignore = "integration test"]
fn test_missing_procfile() {
    TestRunner::default().build(
        default_build_config("tests/fixtures/missing_procfile")
            .expected_pack_result(PackResult::Failure),
        |context| {
            assert_contains!(
                context.pack_stdout,
                "ERROR: No buildpack groups passed detection."
            );
        },
    );
}

#[test]
#[ignore = "integration test"]
fn test_process_overrides() {
    TestRunner::default().build(
        default_build_config("tests/fixtures/web_and_worker_procfile"),
        |context| {
            // Test that the default process command can be overridden.
            // i.e.: `docker run myapp "echo foo"`
            context.start_container(
                ContainerConfig::new().command(["echo 'default process overridden!'"]),
                |container| {
                    let all_log_output = container.logs_wait();
                    assert_empty!(all_log_output.stderr);
                    assert_eq!(all_log_output.stdout, "default process overridden!\n");
                },
            );

            // Test that a named process can be overridden.
            // i.e.: `docker run --entrypoint worker myapp "echo foo"`
            context.start_container(
                ContainerConfig::new()
                    .entrypoint("worker")
                    .command(["echo 'worker process overridden!'"]),
                |container| {
                    let all_log_output = container.logs_wait();
                    assert_empty!(all_log_output.stderr);
                    assert_eq!(all_log_output.stdout, "worker process overridden!\n");
                },
            );
        },
    );
}
