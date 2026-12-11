cask "jkey" do
  version "0.1.0"
  sha256 "9cb2edd69909bfd1b160292af06fde0cd27c14b7f5aa669fa2f0098213952457"

  url "https://github.com/no-vici/jkey/releases/download/v#{version}/jkey-#{version}-universal-apple-darwin.dmg"
  name "jkey"
  desc "Zero-bloat, fast frecency directory jumper for Zsh and Fish"
  homepage "https://github.com/no-vici/jkey"

  binary "jkey"
end
