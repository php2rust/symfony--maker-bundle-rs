<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# Symfony MakerBundle

A port of `symfony/maker-bundle` 1.68.0, the Symfony bundle behind the
`make:*` commands: only the parts that zenstruck/foundry's makers use. MIT;
Symfony source and tests copyright Fabien Potencier. Unofficial, not
affiliated with or endorsed by Symfony.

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
