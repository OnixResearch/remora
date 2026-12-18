{
  description = "remora";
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
        cargoSource = pkgs.lib.cleanSourceWith {
          src = ./.;
          filter = path: type:
            (craneLib.filterCargoSources path type)
            || pkgs.lib.hasInfix "/docs/examples/" (builtins.toString path);
        };
        commonArgs = {
          src = cargoSource;
          strictDeps = true;
          nativeBuildInputs = [ pkgs.git ];
        };
        cargoArtifacts = craneLib.buildDepsOnly commonArgs;
        package = craneLib.buildPackage (commonArgs // { inherit cargoArtifacts; });
        reasoningFeatureNoDefault = craneLib.buildPackage (
          commonArgs
          // {
            inherit cargoArtifacts;
            cargoExtraArgs = "-p remora --no-default-features";
            doCheck = false;
          }
        );
        reasoningFeatureAll = craneLib.buildPackage (
          commonArgs
          // {
            inherit cargoArtifacts;
            cargoExtraArgs = "-p remora --all-features";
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
          dogfood-review-gaps = pkgs.runCommand "remora-dogfood-review-gaps" { nativeBuildInputs = [ pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            python ${self}/scripts/check-dogfood-review-gaps.py \
              --root ${self} \
              --baseline config/remora/dogfood-review-baseline.json \
              --tigerstyle-findings config/remora/dogfood-tigerstyle-clean.json \
              --external-analysis-artifact config/remora/dogfood-external-clean.json \
              --output dogfood-review-report.json
            unset REMORA_BIN
            mkdir -p fake-cargo-target/debug
            ln -s ${package}/bin/remora fake-cargo-target/debug/remora
            CARGO_TARGET_DIR=$PWD/fake-cargo-target python ${self}/scripts/check-dogfood-review-gaps.py \
              --root ${self} \
              --baseline config/remora/dogfood-review-baseline.json \
              --tigerstyle-findings config/remora/dogfood-tigerstyle-clean.json \
              --external-analysis-artifact config/remora/dogfood-external-clean.json \
              --output dogfood-review-cargo-target-report.json
            if python ${self}/scripts/check-dogfood-review-gaps.py \
              --root ${self} \
              --baseline config/remora/dogfood-review-baseline.json \
              --no-cli-ux \
              --tigerstyle-findings config/remora/dogfood-tigerstyle-dirty.json \
              --external-analysis-artifact config/remora/dogfood-external-dirty.json \
              --output dogfood-review-negative-report.json; then
              echo "expected dirty external analyzer dogfood fixture to fail" >&2
              exit 1
            fi
            mkdir -p $out
            cp dogfood-review-report.json dogfood-review-cargo-target-report.json dogfood-review-negative-report.json $out/
          '';
          reasoning-feature-no-default = reasoningFeatureNoDefault;
          reasoning-feature-all = reasoningFeatureAll;
          reasoning-feature-matrix = pkgs.runCommand "remora-reasoning-feature-matrix" {
            nativeBuildInputs = [ pkgs.python3 ];
            noDefaultCheck = reasoningFeatureNoDefault;
            allFeaturesCheck = reasoningFeatureAll;
          } ''
            mkdir -p reasoning-feature-matrix
            cat >reasoning-feature-matrix/reasoning-request.json <<'JSON'
            {
              "purpose": "AssessUpdateRisk",
              "prompt": "Assess a low-risk self-dogfood configuration change.",
              "context": "Feature matrix smoke request for Remora reasoning profile defaults.",
              "response_schema": "RiskAssessment",
              "max_context_bytes": 1024,
              "max_attempts": 1
            }
            JSON
            cat >reasoning-feature-matrix/fake-reasoner <<'SH'
            #!${pkgs.runtimeShell}
            cat >/dev/null
            printf '%s\n' '{"RiskAssessment":{"risk":"Low","summary":"fake reasoner ok","requires_human":false,"evidence":["token-free"]}}'
            SH
            chmod +x reasoning-feature-matrix/fake-reasoner
            ${package}/bin/remora reasoning               --request reasoning-feature-matrix/reasoning-request.json               --dry-run               >reasoning-feature-matrix/default-clankers-dry-run.json
            ${package}/bin/remora reasoning               --request reasoning-feature-matrix/reasoning-request.json               --execute               --binary "$PWD/reasoning-feature-matrix/fake-reasoner"               --cli clankers               --provider fake-provider               --model fake-model               >reasoning-feature-matrix/fake-execute.json
            python - <<'PY'
            import json
            import pathlib
            root = pathlib.Path('reasoning-feature-matrix')
            default = json.loads((root / 'default-clankers-dry-run.json').read_text())
            fake = json.loads((root / 'fake-execute.json').read_text())
            if default.get('command') != 'clankers' or default.get('mode') != 'dry-run':
                raise SystemExit(f'default profile was not clankers dry-run: {default!r}')
            for name, report, command in [('default', default, 'clankers')]:
                attempts = report.get('attempts') or []
                if len(attempts) != 1:
                    raise SystemExit(f'{name} report did not expose exactly one dry-run attempt: {report!r}')
                attempt = attempts[0]
                expected = {'role': 'primary', 'attempt_index': 0, 'cli': command, 'status': 'validated_not_invoked'}
                for key, value in expected.items():
                    if attempt.get(key) != value:
                        raise SystemExit(f'{name} dry-run attempt {key} mismatch: expected {value!r}, got {attempt.get(key)!r}')
                if report.get('accepted_attempt_index') is not None:
                    raise SystemExit(f'{name} dry-run should not select an accepted attempt: {report!r}')
            fake_attempts = fake.get('attempts') or []
            if fake.get('mode') != 'execute' or fake.get('accepted_attempt_index') != 0 or len(fake_attempts) != 1:
                raise SystemExit(f'fake execute report did not expose accepted primary attempt: {fake!r}')
            fake_attempt = fake_attempts[0]
            for key, value in {
                'role': 'primary',
                'attempt_index': 0,
                'cli': 'clankers',
                'provider': 'fake-provider',
                'model': 'fake-model',
                'status': 'accepted',
                'failure_code': None,
            }.items():
                if fake_attempt.get(key) != value:
                    raise SystemExit(f'fake execute attempt {key} mismatch: expected {value!r}, got {fake_attempt.get(key)!r}')
            print(json.dumps({
                'status': 'pass',
                'default_profile': default['command'],
                'checks': ['reasoning-feature-no-default', 'reasoning-feature-all'],
            }, sort_keys=True))
            PY
            mkdir -p $out
            cp -R reasoning-feature-matrix/. $out/
          '';
          remora-self-github-schedule = pkgs.runCommand "remora-self-github-schedule" { nativeBuildInputs = [ pkgs.bash pkgs.diffutils pkgs.nickel pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            export ROOT=${self}
            export OUT_DIR=$PWD/remora-self-github-schedule
            bash ${self}/scripts/check-remora-self-github-schedule.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          review-schedule-reasoning-fallbacks = pkgs.runCommand "remora-review-schedule-reasoning-fallbacks" { nativeBuildInputs = [ pkgs.bash pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            export ROOT=${self}
            export OUT_DIR=$PWD/review-schedule-reasoning-fallbacks
            bash ${self}/scripts/check-review-schedule-reasoning-fallbacks.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          dogfood-operator-stint = pkgs.runCommand "remora-dogfood-operator-stint" { nativeBuildInputs = [ pkgs.bash pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            export ROOT=${self}
            export OUT_DIR=$PWD/operator-stint-dogfood
            bash ${self}/scripts/check-operator-stint-dogfood.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          dogfood-operator-contracts = pkgs.runCommand "remora-dogfood-operator-contracts" { nativeBuildInputs = [ pkgs.bash pkgs.diffutils pkgs.nickel pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            export ROOT=${self}
            export OUT_DIR=$PWD/dogfood-fixture-contracts
            bash ${self}/scripts/check-dogfood-fixture-contracts.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          review-product-template = pkgs.runCommand "remora-review-product-template" { nativeBuildInputs = [ pkgs.bash pkgs.nickel pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            export ROOT=${self}
            export OUT_DIR=$PWD/review-product-template
            bash ${self}/scripts/check-review-product-template.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          review-product-dashboard-discovery = pkgs.runCommand "remora-review-product-dashboard-discovery" { nativeBuildInputs = [ pkgs.bash pkgs.nickel pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            export ROOT=${self}
            export OUT_DIR=$PWD/review-product-dashboard-discovery
            bash ${self}/scripts/check-review-product-dashboard-discovery.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          nickel-pipeline-configs = pkgs.runCommand "remora-nickel-pipeline-configs" { nativeBuildInputs = [ pkgs.bash pkgs.nickel pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            export ROOT=${self}
            export OUT_DIR=$PWD/target/nickel-pipeline-demo
            bash ${self}/scripts/check-nickel-pipeline-configs.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          dashboard-contract-chain = pkgs.runCommand "remora-dashboard-contract-chain" { nativeBuildInputs = [ pkgs.bash pkgs.nickel pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            export ROOT=${self}
            export OUT_DIR=$PWD/dashboard-contract-chain
            bash ${self}/scripts/check-dashboard-contract-chain.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          dashboard-contracts = pkgs.runCommand "remora-dashboard-contracts" { nativeBuildInputs = [ pkgs.bash pkgs.nickel pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            export ROOT=${self}
            export OUT_DIR=$PWD/dashboard-contracts
            bash ${self}/scripts/check-dashboard-contracts.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          service-cron-deployment-loop = pkgs.runCommand "remora-service-cron-deployment-loop" { nativeBuildInputs = [ pkgs.bash pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            export ROOT=${self}
            export OUT_DIR=$PWD/service-cron-deployment-loop
            bash ${self}/scripts/check-service-cron-deployment-loop.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          disposable-forge-dogfood-lane = pkgs.runCommand "remora-disposable-forge-dogfood-lane" { nativeBuildInputs = [ pkgs.bash pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            export ROOT=${self}
            export OUT_DIR=$PWD/disposable-forge-dogfood-lane
            bash ${self}/scripts/check-disposable-forge-dogfood-lane.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          aspen-patch-dry-run = pkgs.runCommand "remora-aspen-patch-dry-run" { nativeBuildInputs = [ pkgs.bash pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
            export ROOT=${self}
            export OUT_DIR=$PWD/aspen-patch-dry-run
            bash ${self}/scripts/check-aspen-patch-dry-run.sh
            mkdir -p $out
            cp -R "$OUT_DIR"/. $out/
          '';
          aspen-cli-patch-publisher = pkgs.runCommand "remora-aspen-cli-patch-publisher" { nativeBuildInputs = [ pkgs.bash pkgs.python3 ]; } ''
            export REMORA_BIN=${package}/bin/remora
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
