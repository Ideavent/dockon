cask "dockon" do
  arch arm: "aarch64", intel: "x64"

  version "0.1.13"
  sha256 arm:   "<REPLACE_WITH_ARM64_DMG_SHA256>",
         intel: "<REPLACE_WITH_X64_DMG_SHA256>"

  url "https://github.com/Ideavent/dockon/releases/download/v#{version}/dockon_#{version}_#{arch}.dmg"
  name "Dockon"
  desc "Local development environment manager for native runtimes and .test HTTPS"
  homepage "https://github.com/Ideavent/dockon"

  livecheck do
    url :url
    strategy :github_latest
  end

  # Matches productName ("dockon") in apps/desktop/src-tauri/tauri.conf.json.
  app "dockon.app"

  uninstall quit:      "dev.dockon.desktop",
            launchctl: "dev.dockon.desktop"

  # ~/Library/Application Support/dev.dockon.dockon is Dockon's data directory
  # (crates/ipc/src/lib.rs) and also holds the default macOS www workspace.
  zap trash: [
    "~/Library/Application Support/dev.dockon.desktop",
    "~/Library/Application Support/dev.dockon.dockon",
    "~/Library/Caches/dev.dockon.desktop",
    "~/Library/LaunchAgents/dev.dockon.desktop.plist",
    "~/Library/Preferences/dev.dockon.desktop.plist",
    "~/Library/Saved Application State/dev.dockon.desktop.savedState",
    "~/Library/WebKit/dev.dockon.desktop",
  ]
end
