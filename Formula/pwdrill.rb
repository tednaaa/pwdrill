class Pwdrill < Formula
  desc "Practice passwords with spaced repetition"
  homepage "https://github.com/tednaaa/pwdrill"
  url "https://github.com/tednaaa/pwdrill.git",
      tag:      "v0.0.0",
      revision: "0000000000000000000000000000000000000000"
  license "GPL-3.0-only"
  head "https://github.com/tednaaa/pwdrill.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
    generate_completions_from_executable(bin/"pwdrill", "--completions")
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/pwdrill --version")
  end
end
