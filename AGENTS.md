## 開発方針

- GitHub Flow で作業し、既定ブランチに直接 push しない。機能・不具合は先に Issue を確認し、なければ作成する。
- コミットと PR 題は日本語の Conventional Commits。変更を検証できたら論理単位でコミットし、節目で push する。
- PR 前に検証し、無断でマージしない。小さな変更は Squash、履歴を残す変更は Merge Commit。Rebase Merge は使わない。
