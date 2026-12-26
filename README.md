<h1 align="center">🦀 dagtoc 📖</h1>

<p align="center">
  <a href="https://crates.io/crates/dagtoc"><img src="https://img.shields.io/crates/v/dagtoc.svg?style=flat-square" /></a>
  <a href="https://crates.io/crates/dagtoc"><img src="https://img.shields.io/crates/d/dagtoc.svg?style=flat-square" /></a>
  <a href="https://github.com/td-sky/dagtoc/actions/workflows/check.yml"><img src="https://github.com/td-sky/dagtoc/actions/workflows/check.yml/badge.svg?style=flat-square" alt="Check"></a>
  <a href="https://github.com/td-sky/dagtoc/actions/workflows/test.yml"><img src="https://github.com/td-sky/dagtoc/actions/workflows/test.yml/badge.svg?style=flat-square" alt="Test"></a>
</p>

<h5 align="center">A command-line tool for adding, getting and deleting contents of pdf</h5>

## Installation

### Language package managers

- Install via _cargo_:

  ```console
  cargo install dagtoc
  ```

### Archlinux

- Install from source code:

  ```console
  paru -S dagtoc
  ```

- Or install binary:

  ```console
  paru -S dagtoc-bin
  ```

## Usage

I will show how to use dagtoc with the files in [demo](./demo/) directory.

### TOC

The carrier format for TOC is [KDL](https://kdl.dev/) which is an excellent document language
for **forest structure**.

Outline looks like:

```
- <title> <page>
```

If it has suboutlines, they are written as the children of node:

```
- <title> <page> {
    - <title1> <page>
    - <title2> <page>
    ...
}
```

You can nest them certainly! See [Makefile.kdl](./demo/Makefile.kdl) for a real TOC.

### Add TOC

```console
dagtoc add Makefile-NOTOC.pdf --toc Makefile.kdl -o Makefile.pdf
```

Additionally, you can use `-x` to specify the page number offset (+/-) for added TOC.
It would help you amend the TOC whose page numbers are all offset by the same constant.
**Page outbound error will occur if the number of any page is reduced to non-positive number.**

### Delete TOC

```console
dagtoc delete Makefile.pdf -o Makefile-NOTOC.pdf
```

### Get TOC

```console
dagtoc get Makefile.pdf > Makefile.kdl
```

Additionally, you can use `-x` to specify the page number offset (+/-) for got TOC.
It would help you amend the TOC of pdf whose page numbers are all offset by the same constant.
**Page number will be empty if it is reduce to non-positive number.**

### Check TOC

```console
dagtoc check Makefile.pdf
```

Checking the page numbers are increasing and not empty in the pdf.

## Remember dagtoc

dagtoc = delete-add-get-TOC
