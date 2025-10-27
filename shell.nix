# Backwards compatibility for nix-shell users
# For flake users, use: nix develop
(import (
  fetchTarball {
    url = "https://github.com/edolstra/flake-compat/archive/master.tar.gz";
    sha256 = "0pf91b8zkyr49zj9vz4djvx986mxk3kw60zhzg8xw4bcwx3j9yyp";
  }
) {
  src = ./.;
}).shellNix
