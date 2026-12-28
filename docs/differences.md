# Differences from PHP

Approved by the owner on 2026-12-28. Each row has an open issue. A new
difference needs a row, an issue and the owner's approval.

| PHP | This port | Issue |
| --- | --- | --- |
| All makers and templates of the bundle are available | Only the parts that Foundry uses (decision of December 25) | [4](https://github.com/php2rust/symfony--maker-bundle-rs/issues/4) |
| A template is a PHP file | A template is a Rust object | [5](https://github.com/php2rust/symfony--maker-bundle-rs/issues/5) |
| The class loader of Composer finds the classes | The application must register its class prefixes | [6](https://github.com/php2rust/symfony--maker-bundle-rs/issues/6) |
