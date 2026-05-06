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
              --output dogfood-review-report.json
            mkdir -p $out
            cp dogfood-review-report.json $out/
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
