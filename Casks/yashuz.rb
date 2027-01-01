cask "yashuz" do
  arch arm: "aarch64", intel: "x86_64"

  version "1.8.8"
  sha256 :no_check

  url "https://github.com/Workoug23123/YaShuz/releases/download/v#{version}/YaShuz-#{version}-#{arch}.dmg"
  name "YaShuz"
  desc "Lightweight native Yandex Music desktop client built with Rust, Slint, and Skia"
  homepage "https://github.com/Workoug23123/YaShuz"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on macos: ">= :sonoma"

  app "YaShuz.app"

  postflight do
    system_command "/usr/bin/xattr",
                   args: ["-cr", "#{appdir}/YaShuz.app"],
                   sudo: false
  end

  zap trash: [
    "~/Library/Application Support/YaShuz",
    "~/Library/Application Support/yashuz",
    "~/Library/Caches/YaShuz",
    "~/Library/Caches/yashuz",
    "~/Library/LaunchAgents/com.yashuz.app.plist",
    "~/Library/Preferences/com.yashuz.app.plist",
  ]
end
