<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# symfony--maker-bundle-rs

## Purpose

The main purpose of php2rust is to support the migration of applications
built on PHP's Symfony framework to Rust. The long-term goal is to replace
all non-Rust code in those applications while preserving application behavior.

Dependencies are ported as separate projects to keep the code modular,
reduce complexity, and make each component easier to develop and maintain.

**These ports are migration components, not drop-in replacements for PHP
packages.** They provide building blocks for converting applications to Rust;
they are not intended to be installed in an existing PHP application as
package substitutes. Supported behavior is limited to each project's
documented scope.

An unofficial Rust port of [symfony/maker-bundle](https://github.com/symfony/maker-bundle) 1.68.0 (MakerBundle), the Symfony bundle behind the `make:*` commands: only the parts zenstruck/foundry's makers use. It builds on php2rust/symfony--symfony-rs. The upstream revision is pinned in `parity/packages.tsv`; `parity/classes/` lists every upstream file and whether it is ported.

## Scope

Only the parts Foundry uses: `MakerCommand`, `Generator`, `FileManager`,
`ConsoleStyle`, `DependencyBuilder`, `InputConfiguration`, the maker
interfaces with `AbstractMaker`'s helpers, `Str`, three methods of
`Validator`, the autoloader, link and class name classes of `Util`, the
console error subscriber, and the bundle with its configuration and the
services of these classes.

Left out:

- `MakerBundle`'s own makers (`make:entity`, `make:controller`, ...), their
  templates and `config/makers.php`
- the Doctrine, Security, Docker, Renderer and Twig helpers, the class and
  YAML source manipulators, `EventRegistry`, `TemplateComponentGenerator`
  and `make:decorator`'s helper and compiler pass, with their services
- `Generator`'s `generateFile()`, `generateTemplate()`,
  `generateController()` and `generateClassFromClassData()`
- `Validator`'s other methods, which only the other makers call

The class and test lists name these parts `n/a`, by the owner's decision of
2026-12-25.

## Differences from PHP

- A template is an object, not a file name with an array of variables. It
  implements `Template`: `name()` is upstream's template name, and
  `render()` gets the variables `Generator` adds (`class_name`,
  `namespace`, `relative_path`). The template's own variables are its
  fields. A template file can be compiled in with askama; set
  `escape = "none"`, as PHP's templates escape nothing.
- `Generator::write_changes()` and `FileManager::dump_file()` take the
  console style that names the written files. PHP gives it to the file
  manager before (`setIO()`).
- `class_exists()` and Composer's class loader are those of
  symfony-error-handler's `engine`. An application registers there a
  `ClassLoader` with the prefixes of its `composer.json`, and declares the
  classes of the packages its makers depend on.
- A maker's class metadata names its command: `services::with_command()`
  declares `getCommandName()` and `getCommandDescription()`, which the
  container's compiler pass reads. `services::maker_value()` makes the
  service.

## Status

| Package | Tests | Ported | n/a | Pending |
|---|---:|---:|---:|---:|
| symfony/maker-bundle | 255 | 37 | 218 | 0 |
| **Total** | 255 | 37 | 218 | 0 |

[docs/differences.md](docs/differences.md) lists the differences from PHP,
each with its issue.

## Checks

There is no hosted CI. Run every gate locally, from any directory:

```sh
python scripts/port_check.py
```

It runs `cargo +nightly fmt --check` (rustfmt.toml has nightly-only options),
clippy with `-D warnings` with and without `--all-features`,
`cargo test --workspace --all-features`, the script tests and the sources,
parity and classes checks. It reuses `dev_check.py full`. Every check runs
even after a failure; the failures are listed at the end.

Not affiliated with or endorsed by Symfony or the MakerBundle authors. See LICENSE and LICENSE-UPSTREAM for copyright and license notices.
