class Pwdrill < Formula
  desc "Practice passwords with spaced repetition"
  homepage "https://github.com/tednaaa/pwdrill"
  url "https://github.com/tednaaa/pwdrill.git",
      tag:      "v0.2.0",
      revision: "6fbe923ab3ee235c277f8a18629d05db838bb207"
  license "GPL-3.0-only"
  head "https://github.com/tednaaa/pwdrill.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
    generate_completions_from_executable(bin/"pwdrill", "--completions")

    (pkgshare/"pwdrill.sh").write <<~SH
      #!/bin/bash
      # <swiftbar.type>streamable</swiftbar.type>
      # <swiftbar.hideAbout>true</swiftbar.hideAbout>
      # <swiftbar.hideRunInTerminal>true</swiftbar.hideRunInTerminal>
      # <swiftbar.hideLastUpdated>true</swiftbar.hideLastUpdated>
      # <swiftbar.hideDisablePlugin>true</swiftbar.hideDisablePlugin>
      exec "#{opt_bin}/pwdrill" watch --format swiftbar
    SH
    chmod 0755, pkgshare/"pwdrill.sh"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/pwdrill --version")
  end
end
