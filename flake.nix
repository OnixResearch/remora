{
  description = "changebot";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  inputs.flake-utils.url = "github:numtide/flake-utils";
  inputs.crane.url = "github:ipetkov/crane";
  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      crane,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs { inherit system; };
        craneLib = crane.mkLib pkgs;
        commonArgs = {
          src = craneLib.cleanCargoSource ./.;
          strictDeps = true;
          nativeBuildInputs = [ pkgs.git ];
        };
        cargoArtifacts = craneLib.buildDepsOnly commonArgs;
        package = craneLib.buildPackage (commonArgs // { inherit cargoArtifacts; });
        hermesOnlyPackage = craneLib.buildPackage (
          commonArgs
          // {
            inherit cargoArtifacts;
            cargoExtraArgs = "--no-default-features --features hermes";
            doCheck = false;
          }
        );
        reasoningFeatureNoDefault = craneLib.buildPackage (
          commonArgs
          // {
            inherit cargoArtifacts;
            cargoExtraArgs = "-p changebot --no-default-features";
            doCheck = false;
          }
        );
        reasoningFeatureHermes = craneLib.buildPackage (
          commonArgs
          // {
            inherit cargoArtifacts;
            cargoExtraArgs = "-p changebot --no-default-features --features hermes";
            doCheck = false;
          }
        );
        reasoningFeatureAll = craneLib.buildPackage (
          commonArgs
          // {
            inherit cargoArtifacts;
            cargoExtraArgs = "-p changebot --all-features";
            doCheck = false;
          }
        );
      in
      {
        packages.default = package;
        checks = {
          inherit package;
          clippy = craneLib.cargoClippy (
            commonArgs
            // {
              inherit cargoArtifacts;
              cargoClippyExtraArgs = "--all-targets -- -D warnings";
            }
          );
          fmt = craneLib.cargoFmt commonArgs;
          test = craneLib.cargoNextest (
            commonArgs
            // {
              inherit cargoArtifacts;
              cargoExtraArgs = "--workspace";
              partitions = 1;
              partitionType = "count";
            }
          );
          dogfood-review-gaps = pkgs.runCommand "changebot-dogfood-review-gaps" { nativeBuildInputs = [ pkgs.python3 ]; } ''
            export CHANGEBOT_BIN=${package}/bin/changebot
            python ${self}/scripts/check-dogfood-review-gaps.py \
              --root ${self} \
              --baseline config/changebot/dogfood-review-baseline.json \
              --tigerstyle-findings config/changebot/dogfood-tigerstyle-clean.json \
              --external-analysis-artifact config/changebot/dogfood-external-clean.json \
              --output dogfood-review-report.json
            unset CHANGEBOT_BIN
            mkdir -p fake-cargo-target/debug
            ln -s ${package}/bin/changebot fake-cargo-target/debug/changebot
            CARGO_TARGET_DIR=$PWD/fake-cargo-target python ${self}/scripts/check-dogfood-review-gaps.py \
              --root ${self} \
              --baseline config/changebot/dogfood-review-baseline.json \
              --tigerstyle-findings config/changebot/dogfood-tigerstyle-clean.json \
              --external-analysis-artifact config/changebot/dogfood-external-clean.json \
              --output dogfood-review-cargo-target-report.json
            if python ${self}/scripts/check-dogfood-review-gaps.py \
              --root ${self} \
              --baseline config/changebot/dogfood-review-baseline.json \
              --no-cli-ux \
              --tigerstyle-findings config/changebot/dogfood-tigerstyle-dirty.json \
              --external-analysis-artifact config/changebot/dogfood-external-dirty.json \
              --output dogfood-review-negative-report.json; then
              echo "expected dirty external analyzer dogfood fixture to fail" >&2
              exit 1
            fi
            mkdir -p $out
            cp dogfood-review-report.json dogfood-review-cargo-target-report.json dogfood-review-negative-report.json $out/
          '';
          reasoning-feature-no-default = reasoningFeatureNoDefault;
          reasoning-feature-hermes = reasoningFeatureHermes;
          reasoning-feature-all = reasoningFeatureAll;
          reasoning-feature-matrix = pkgs.runCommand "changebot-reasoning-feature-matrix" {
            nativeBuildInputs = [ pkgs.python3 ];
            noDefaultCheck = reasoningFeatureNoDefault;
            hermesCheck = reasoningFeatureHermes;
            allFeaturesCheck = reasoningFeatureAll;
          } ''
            mkdir -p reasoning-feature-matrix
            cat >reasoning-feature-matrix/reasoning-request.json <<'JSON'
            {
              "purpose": "AssessUpdateRisk",
              "prompt": "Assess a low-risk self-dogfood configuration change.",
              "context": "Feature matrix smoke request for Changebot reasoning profile defaults.",
              "response_schema": "RiskAssessment",
              "max_context_bytes": 1024,
              "max_attempts": 1
            }
            JSON
            ${package}/bin/changebot hermes               --request reasoning-feature-matrix/reasoning-request.json               --dry-run               >reasoning-feature-matrix/default-clankers-dry-run.json
            ${hermesOnlyPackage}/bin/changebot hermes               --request reasoning-feature-matrix/reasoning-request.json               --dry-run               >reasoning-feature-matrix/hermes-only-dry-run.json
            python - <<'PY'
            import json
            import pathlib
            root = pathlib.Path('reasoning-feature-matrix')
            default = json.loads((root / 'default-clankers-dry-run.json').read_text())
            hermes = json.loads((root / 'hermes-only-dry-run.json').read_text())
            if default.get('command') != 'clankers' or default.get('mode') != 'dry-run':
                raise SystemExit(f'default profile was not clankers dry-run: {default!r}')
            if hermes.get('command') != 'hermes' or hermes.get('mode') != 'dry-run':
                raise SystemExit(f'hermes-only profile was not hermes dry-run: {hermes!r}')
            print(json.dumps({
                'status': 'pass',
                'default_profile': default['command'],
                'hermes_only_profile': hermes['command'],
                'checks': ['reasoning-feature-no-default', 'reasoning-feature-hermes', 'reasoning-feature-all'],
            }, sort_keys=True))
            PY
            mkdir -p $out
            cp -R reasoning-feature-matrix/. $out/
          '';
          changebot-self-github-schedule = pkgs.runCommand "changebot-self-github-schedule" { nativeBuildInputs = [ pkgs.bash pkgs.diffutils pkgs.nickel pkgs.python3 ]; } ''
            export CHANGEBOT_BIN=${package}/bin/changebot
            export ROOT=${self}
            export OUT_DIR=$PWD/changebot-self-github-schedule
            bash ${self}/scripts/check-changebot-self-github-schedule.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          dogfood-operator-stint = pkgs.runCommand "changebot-dogfood-operator-stint" { nativeBuildInputs = [ pkgs.bash pkgs.python3 ]; } ''
            export CHANGEBOT_BIN=${package}/bin/changebot
            export ROOT=${self}
            export OUT_DIR=$PWD/operator-stint-dogfood
            bash ${self}/scripts/check-operator-stint-dogfood.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          dogfood-operator-contracts = pkgs.runCommand "changebot-dogfood-operator-contracts" { nativeBuildInputs = [ pkgs.bash pkgs.diffutils pkgs.nickel pkgs.python3 ]; } ''
            export CHANGEBOT_BIN=${package}/bin/changebot
            export ROOT=${self}
            export OUT_DIR=$PWD/dogfood-fixture-contracts
            bash ${self}/scripts/check-dogfood-fixture-contracts.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          service-cron-deployment-loop = pkgs.runCommand "changebot-service-cron-deployment-loop" { nativeBuildInputs = [ pkgs.bash pkgs.python3 ]; } ''
            export CHANGEBOT_BIN=${package}/bin/changebot
            export ROOT=${self}
            export OUT_DIR=$PWD/service-cron-deployment-loop
            bash ${self}/scripts/check-service-cron-deployment-loop.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          disposable-forge-dogfood-lane = pkgs.runCommand "changebot-disposable-forge-dogfood-lane" { nativeBuildInputs = [ pkgs.bash pkgs.python3 ]; } ''
            export CHANGEBOT_BIN=${package}/bin/changebot
            export ROOT=${self}
            export OUT_DIR=$PWD/disposable-forge-dogfood-lane
            bash ${self}/scripts/check-disposable-forge-dogfood-lane.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          aspen-patch-dry-run = pkgs.runCommand "changebot-aspen-patch-dry-run" { nativeBuildInputs = [ pkgs.bash pkgs.python3 ]; } ''
            export CHANGEBOT_BIN=${package}/bin/changebot
            export ROOT=${self}
            export OUT_DIR=$PWD/aspen-patch-dry-run
            bash ${self}/scripts/check-aspen-patch-dry-run.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          aspen-cli-patch-publisher = pkgs.runCommand "changebot-aspen-cli-patch-publisher" { nativeBuildInputs = [ pkgs.bash pkgs.python3 ]; } ''
            export CHANGEBOT_BIN=${package}/bin/changebot
            export ROOT=${self}
            export OUT_DIR=$PWD/aspen-cli-patch-publisher
            bash ${self}/scripts/check-aspen-cli-patch-publisher.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
        };
        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            cargo-nextest
            nickel
            rustup
          ];
        };
      }
    );
}
