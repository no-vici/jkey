cask "jkey" do
  version "0.1.0"
  sha256 "95502f0220e2d14e13b29e0f8d515577071f41b5ed4b9768188dd735e47061b4"

  url "https://github.com/no-vici/jkey/releases/download/v#{version}/jkey-#{version}-universal-apple-darwin.dmg"
  name "jkey"
  desc "Zero-bloat, fast frecency directory jumper for Zsh and Fish"
  homepage "https://github.com/no-vici/jkey"

  binary "jkey"
end
