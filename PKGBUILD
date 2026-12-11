pkgname=jkey
pkgver=0.1.0
pkgrel=1
pkgdesc="Zero-bloat, fast frecency directory jumper for Zsh and Fish"
arch=('x86_64' 'aarch64')
url="https://github.com/no-vici/jkey"
license=('GPL-3.0-only')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz")
sha256sums=('SKIP')

build() {
  cd "$pkgname-$pkgver"
  cargo build --release --locked 2>/dev/null || cargo build --release
}

package() {
  cd "$pkgname-$pkgver"
  install -Dm755 "target/release/$pkgname" "$pkgdir/usr/bin/$pkgname"
}
