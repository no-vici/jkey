cask "jkey" do
  version "0.1.0"
  sha256 "REPLACE_WITH_DMG_SHA256"

  url "https://github.com/no-vici/jkey/releases/download/v#{version}/jkey-#{version}-universal-apple-darwin.dmg"
  name "jkey"
  desc "Zero-bloat, fast frecency directory jumper for Zsh and Fish"
  homepage "https://github.com/no-vici/jkey"

  binary "jkey"
end
