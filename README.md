# tree-sitter-kuai

Tree-sitter grammar and Neovim highlights for Kuai (`.ku`).

## Neovim

With [nvim-treesitter](https://github.com/nvim-treesitter/nvim-treesitter#adding-custom-languages)
on its main branch, register Kuai before installing parsers.

```lua
vim.filetype.add({ extension = { ku = "kuai" } })

vim.api.nvim_create_autocmd("User", {
    pattern = "TSUpdate",
    callback = function()
        require("nvim-treesitter.parsers").kuai = {
            install_info = {
                url = "https://github.com/yslib/tree-sitter-kuai",
                queries = "queries/neovim",
            },
        }
    end,
})

vim.api.nvim_create_autocmd("FileType", {
    pattern = "kuai",
    callback = function(ev) vim.treesitter.start(ev.buf) end,
})
```

Run `:TSInstall kuai` and open a `.ku` file. Use `:Inspect` to check highlights
and `:TSUpdate kuai` to update. For local development, replace `url` with
`path = "/path/to/tree-sitter-kuai"`.

## Development

The generated parser is checked in. Run the tests from the repository root
with the Tree-sitter CLI and a C compiler.

```sh
tree-sitter test
tree-sitter build -o kuai.so
nvim --clean --headless -l test/neovim.lua
```

To sync the grammar from a Kuai checkout, run the generator and commit the
updated `grammar.js`, `queries/neovim/highlights.scm` and `src/` together.

```sh
cargo run --locked --manifest-path codegen/Cargo.toml -- ../Kuai/crates/kuai-syntax/GRAMMAR.ebnf
tree-sitter generate --js-runtime native
tree-sitter test
```

Append `--check` to the Cargo command to check for stale grammar or queries.
With `kuaifmt` on PATH, pass `../Kuai/crates/kuai-syntax/tests/cases` to
`test/neovim.lua` to check the compiler fixtures before and after formatting.
