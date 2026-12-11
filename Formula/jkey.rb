class Jkey < Formula
  desc "Zero-bloat, fast frecency directory jumper for Zsh and Fish"
  homepage "https://github.com/no-vici/jkey"
  url "https://github.com/no-vici/jkey/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "4c5701cea03b761a3a58a89ef7d407a7d2f8a66f0d1f83c0277846130b58e9cc"
  license "GPL-3.0-only"
  head "https://github.com/no-vici/jkey.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  test do
    assert_match "jkey", shell_output("#{bin}/jkey --help")
  end
end
