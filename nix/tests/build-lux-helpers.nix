{pkgs}: let
  fetched = pkgs.fetchFromGitHub {
    owner = "NTBBloodbath";
    repo = "fallo";
    rev = "c2efe9ad31c97265afb696b62e90312a6b944dc2";
    hash = "sha256-imyKEDvbn9EWJ8Cm54v5sUKZV2fZuBTT3du+1ipKgW4=";
  };

  # `fallo` still ships a v1 lockfile. Upgrade it to the
  # current format so the helpers can build the project.
  # FIXME(vhyrro): Remove this once fallo adopts new lockfile format.
  upgradedLockAttrs = let
    lock = builtins.fromJSON (builtins.readFile "${fetched}/lux.lock");
  in
    lock
    // {version = "2.0.0";}
    // builtins.mapAttrs (_: section:
      section
      // {
        entrypoints = builtins.listToAttrs (map (id: {
          name = section.rocks.${id}.name;
          value = id;
        }) (section.entrypoints or []));
      })
    (removeAttrs lock ["version"]);

  upgradedLock =
    builtins.toFile "fallo.lux.lock" (builtins.toJSON upgradedLockAttrs);

  platformLock = let
    legacySections = removeAttrs upgradedLockAttrs ["version"];
    topLevelOnlyId = "0000000000000000000000000000000000000000000000000000000000000000";
    topLevelOnlyRock = {
      name = "top-level-only-dependency";
      version = "0.0.0-1";
      source = "luarocks_rockspec+https://example.invalid/";
      hashes = {
        rockspec = "sha256-uU0nuZNNPgilLlLX2n2r+sSE7+N6U4DukIj3rOLvzek=";
        source = "sha256-uU0nuZNNPgilLlLX2n2r+sSE7+N6U4DukIj3rOLvzek=";
      };
    };
    withTopLevelOnlyRock = section:
      section
      // {
        rocks = section.rocks // {${topLevelOnlyId} = topLevelOnlyRock;};
        entrypoints = section.entrypoints // {top-level-only-dependency = topLevelOnlyId;};
      };
  in
    builtins.toFile "fallo-platform.lux.lock" (builtins.toJSON (
      upgradedLockAttrs
      // builtins.mapAttrs (_: withTopLevelOnlyRock) legacySections
      // {platforms = {linux = legacySections;};}
    ));

  src = pkgs.runCommand "fallo-src" {} ''
    mkdir -p $out
    cp -r ${fetched}/. $out/
    chmod -R u+w $out
    cp ${upgradedLock} $out/lux.lock
  '';

  lua = pkgs.lua5_1_lux.override {
    packageOverrides = _final: _prev: {lux-lua = pkgs.lux-lua51.debug;};
  };

  buildLuxApplication = pkgs.buildLuxApplication {
    inherit lua;
    lux-cli = pkgs.lux-cli.debug;
  };

  buildLuxPackage = pkgs.buildLuxPackage {
    inherit lua;
    lux-cli = pkgs.lux-cli.debug;
  };

  mkTest = name: deps: let
    fallo = buildLuxApplication (
      {
        pname = "fallo";
        version = "0-unstable-2026-03-25";
        inherit src;
        doCheck = true;
        postInstall = ''
          cat > "$out/test-entrypoint.lua" <<'LUA'
          local Result = require("fallo")
          local ok = Result.ok(42)
          assert(ok.value == 42)
          print("fallo loaded via lux.loader")
          LUA
        '';
        runArgs = ["test-entrypoint.lua"];
      }
      // deps
    );
  in
    pkgs.runCommandLocal name {} ''
      set -euo pipefail
      ${fallo}/bin/fallo | grep -q "fallo loaded via lux.loader"
      touch "$out"
    '';
in {
  fetchLuxDeps = mkTest "build-lux-helpers-test" {
    luxHash = "sha256-XaA9FtwHtm8BSvjTyRHvAkgCZpbo48gNI5yfNQuRL78=";
  };

  importLuxLock = mkTest "build-lux-helpers-import-lock-test" {
    luxDeps = pkgs.importLuxLock {
      lockFileContents = builtins.readFile platformLock;
    };
  };

  luxLock = mkTest "build-lux-helpers-lux-lock-test" {
    luxLock = platformLock;
  };

  luxVendorDir = mkTest "build-lux-helpers-lux-vendor-dir-test" {
    luxVendorDir = pkgs.importLuxLock {
      lockFileContents = builtins.readFile upgradedLock;
    };
  };

  withPackages = let
    fallo = buildLuxPackage {
      pname = "fallo";
      version = "0-unstable-2026-03-25";
      inherit src;
      luxHash = "sha256-XaA9FtwHtm8BSvjTyRHvAkgCZpbo48gNI5yfNQuRL78=";
    };
  in
    pkgs.runCommandLocal "build-lux-helpers-with-packages-test" {} ''
      set -euo pipefail
      ${lua.withPackages (_: [fallo])}/bin/lua -e '
        local Result = require("fallo")
        local ok = Result.ok(42)
        assert(ok.value == 42)
        local cjson = require("cjson")
        assert(cjson.encode({ok = true}) == "{\"ok\":true}")
        print("fallo loaded via withPackages")
      '
      touch "$out"
    '';
}
