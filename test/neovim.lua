-- Run from the grammar repository after building kuai.so.
assert(vim.treesitter.language.add("kuai", { path = vim.fn.fnamemodify("kuai.so", ":p") }))
local query = vim.treesitter.query.parse("kuai", table.concat(vim.fn.readfile("queries/neovim/highlights.scm"), "\n"))

local function check(source, path)
    local tree = vim.treesitter.get_string_parser(source, "kuai"):parse()[1]
    local root = tree:root()
    assert(not root:has_error(), path .. "\n" .. root:sexpr())
    return root
end

local function highlights(source)
    local result = {}
    for id, node in query:iter_captures(check(source, "highlight sample"), source) do
        local text = vim.treesitter.get_node_text(node, source)
        result[text .. " " .. query.captures[id]] = true
    end
    for _, want in ipairs({
        "std module", "gpu attribute", "device variable.parameter", "env keyword.type",
        "E module", ".. operator", "avg variable.member", "score function", "F type.parameter",
        "f32 type.builtin", "_ constant.builtin", "N constant", "math attribute",
        "sum function.call", "i variable.parameter", "j variable.parameter", "| operator",
        "if keyword.conditional", "< operator", "< punctuation.bracket", ".5 number.float",
        "norm function.method.call", "inline attribute", "// note comment",
    }) do
        assert(result[want], "missing capture: " .. want)
    end
end

local sample = table.concat(vim.fn.readfile("test/highlight/kuai.ku"), "\n")
highlights(sample)
print("Kuai Neovim highlights passed")

-- Optionally check the compiler's valid fixtures before and after formatting.
if arg[1] then
    local function format(source)
        local result = vim.system({ "kuaifmt", "-" }, { stdin = source }):wait(5000)
        assert(result.code == 0, result.stderr)
        return result.stdout
    end
    highlights(format(sample))
    local paths = vim.fn.globpath(arg[1], "**/valid/*.ku", false, true)
    assert(#paths > 0, "No fixtures under " .. arg[1])
    for _, path in ipairs(paths) do
        local source = table.concat(vim.fn.readfile(path), "\n")
        check(source, path)
        check(format(source), path)
    end
    print(#paths .. " Kuai fixtures passed before and after formatting")
end
