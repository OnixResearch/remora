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
