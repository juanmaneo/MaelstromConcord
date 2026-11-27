{
  description = "Build environment for the Alliance and Coriolis Oracle suites";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.11";
    cmakeNixpkgs.url = "github:NixOS/nixpkgs/nixos-24.11";
  };

  outputs = { self, nixpkgs, cmakeNixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      cmakePkgs = import cmakeNixpkgs { inherit system; };
      python = pkgs.python312.withPackages (packages: [
        packages.doit
        packages.setuptools
      ]);
      suiteTop = "/opt/coriolis-2.x/Linux.x86_64/Release.Shared/install";
    in {
      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          autoconf
          automake
          bison
          boost
          bzip2
          cargo
          eigen
          flex
          gcc14
          git
          gmp
          gnumake
          lemon-graph
          libtool
          motif
          pkg-config
          python
          rapidjson
          rustc
          tcl
          zlib
          xorg.libXpm
          xorg.libXt
          libsForQt5.qtbase
          libsForQt5.qtsvg
          libsForQt5.qwt
          # Coriolis 2.5 sets a CMake policy removed by CMake 4.
          cmakePkgs.cmake
        ];

        shellHook = ''
          export ALLIANCE_TOP="${suiteTop}"
          export CORIOLIS_TOP="${suiteTop}"
          export PATH="${suiteTop}/bin:$PATH"
          export PYTHONPATH="${suiteTop}/lib64/python3/dist-packages''${PYTHONPATH:+:$PYTHONPATH}"
          export LD_LIBRARY_PATH="${suiteTop}/lib:${suiteTop}/lib64''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
        '';
      };
    };
}
