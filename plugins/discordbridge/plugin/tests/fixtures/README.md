# Physis parser fixture provenance

`gcshop.exh` and `gcshop_1441792.exd` are the genuine small EXH/EXD fixtures
from physis 0.7.1's `resources/tests` directory. They are included solely to
exercise the plugin's offline parser and are not game data copied from an
installed client.

- Source: https://crates.io/crates/physis/0.7.1
- Upstream repository: https://github.com/redstrate/Physis
- Upstream license: GPL-3.0-or-later
- `gcshop.exh` SHA-256: `8e2380e3bf6c1f8e9bad0053842b1094b42ea51bfe2862dc8930e9c220420532`
- `gcshop_1441792.exd` SHA-256: `1acc651967b99ac526e62f10a27e9de92cf36f85a89d81736e3ed7c758634f8d`

The `game-data` feature is GPL-linked through the exact physis 0.7.1
dependency. Distribution and source-obligation review is required before
shipping; this fixture does not authorize game reads or deployment.
