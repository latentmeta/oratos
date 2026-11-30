# Homebrew Formula for Oratos
#
# Publish to latentmeta/homebrew-tap as Formula/oratos.rb
# Update url/sha256 on each release from GitHub Release assets + SHA256SUMS.
class Oratos < Formula
  desc "Website visibility intelligence for SEO, accessibility, structured data, and AI readiness"
  homepage "https://github.com/latentmeta/oratos"
  version "0.3.3"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/latentmeta/oratos/releases/download/v#{version}/oratos-v#{version}-macos-aarch64.tar.gz"
      sha256 "35293f366e2a39610aa682f199e2f2f13e5eacbde39a7f025fcb12b994d4e381"
    end
    on_intel do
      url "https://github.com/latentmeta/oratos/releases/download/v#{version}/oratos-v#{version}-macos-x86_64.tar.gz"
      sha256 "48e995ec27a0c19426a204a3afdcb1e1060519eb9d65480fc2ee07c7aa765a76"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/latentmeta/oratos/releases/download/v#{version}/oratos-v#{version}-linux-aarch64.tar.gz"
      sha256 "c5fca593fffcacb42b78a409a74e97b3aca11230af5d1e0f1c8e882f744233fd"
    end
    on_intel do
      url "https://github.com/latentmeta/oratos/releases/download/v#{version}/oratos-v#{version}-linux-x86_64.tar.gz"
      sha256 "63fbd989c75c5f1572c5a2fd22387edf46a1e5e922ded5dbf8984479d169a668"
    end
  end

  def install
    bin.install "oratos"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/oratos --version")
  end
end
