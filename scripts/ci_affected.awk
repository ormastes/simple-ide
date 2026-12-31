# Which specs a change reaches, and which of them fit into a short run.
#
# Input files: 1. the changed files, 2. every module (src/**.spl) after the toolchain
# step has put the shared ones in place, 3. the specs that CI runs.
# Follows `use` from each spec. Prints one line for each reached spec:
#   run|left <TAB> <modules> <TAB> <spec> <TAB> <reason>
# Changed specs come first, then the smaller ones. All that run share one program,
# so a spec is taken while all modules together stay within -v budget.
#
# An import that no file answers counts as a change if its name matches a changed file:
# a spec is rather named once too often than left out.
function place(path) { # src/office/x.spl is built as src/app/office/x.spl
    if (path ~ /^src\// && path !~ /^src\/(app|lib)\//) sub(/^src\//, "src/app/", path)
    return path
}
function stem(path) { sub(/.*\//, "", path); sub(/\.spl$/, "", path); return path }
function find(name,    b, s, path) {
    for (b = 1; b <= bases; b++) for (s = 1; s <= 3; s++) {
        path = base[b] name ending[s]
        if (path in module) return path
    }
    return ""
}
# The file behind a.b.c.name: the whole path, or without its last part.
function resolve(path,    parts, n, name, i, found, first, tries) {
    n = split(path, parts, "."); first = parts[1]
    for (tries = 0; tries < 2 && n - tries > 0; tries++) {
        name = ""
        for (i = (first == "std" || first == "lib" || first == "app") ? 2 : 1; i <= n - tries; i++) name = name (name == "" ? "" : "/") parts[i]
        if (name == "") return ""
        if (first == "app") { bases = 1; base[1] = "src/app/" }
        else {
            bases = split("src/lib/ src/lib/common/ src/lib/nogc_sync_mut/ src/lib/nogc_async_mut/ src/lib/gc_async_mut/ src/lib/nogc_async_mut_noalloc/ src/lib/gc_sync_mut/", base, " ")
            if (first != "std" && first != "lib") base[++bases] = "src/app/"
        }
        if ((found = find(name)) != "") return found
    }
    return ""
}
function read(file,    line, path, target, n, parts) {
    if (file in imports) return
    imports[file] = ""
    while ((getline line < file) > 0) {
        if (line !~ /^[ \t]*((pub|export)[ \t]+)?use[ \t]+[A-Za-z_]/) continue
        sub(/^[ \t]*((pub|export)[ \t]+)?use[ \t]+/, "", line)
        match(line, /^[A-Za-z_0-9.]+/); path = substr(line, 1, RLENGTH); sub(/\.$/, "", path)
        if ((target = resolve(path)) != "") imports[file] = imports[file] " " target
        else {
            n = split(path, parts, ".")
            if (parts[n] in stems || (n > 1 && parts[n - 1] in stems)) unclear[file] = path
        }
    }
    close(file)
}
BEGIN { split(".spl /__init__.spl /mod.spl", ending, " "); FS = "\n" }
FILENAME == ARGV[1] { changed[place($0)] = $0; if ($0 ~ /^src\/.*\.spl$/) stems[stem($0)] = 1; next }
FILENAME == ARGV[2] { module[$0] = 1; next }
{ specs[++count] = $0 }
END {
    for (i = 1; i <= count; i++) {
        spec = specs[i]; split("", seen); top = 1; stack[1] = spec; seen[spec] = 1; size = 0; why = ""
        if (spec in changed) why = "changed"
        while (top > 0) {
            file = stack[top--]; read(file)
            if (why == "" && file != spec && file in changed) why = "loads " changed[file]
            if (why == "" && file in unclear) why = "may load a changed file: " unclear[file]
            n = split(imports[file], next_file, " ")
            for (j = 1; j <= n; j++) if (!(next_file[j] in seen)) { seen[next_file[j]] = 1; stack[++top] = next_file[j]; size++ }
        }
        if (why == "") continue
        list = ""; for (file in seen) list = list " " file
        reached[++hits] = i; files[i] = list; sizes[i] = size; reason[i] = why
    }
    for (a = 1; a <= hits; a++) { # changed first, then small ones, then by name
        for (b = a; b > 1; b--) {
            x = reached[b]; y = reached[b - 1]
            cx = reason[x] == "changed"; cy = reason[y] == "changed"
            if (cx < cy || (cx == cy && (sizes[x] > sizes[y] || (sizes[x] == sizes[y] && x > y)))) break
            reached[b] = y; reached[b - 1] = x
        }
    }
    total = 0
    for (a = 1; a <= hits; a++) {
        i = reached[a]; n = split(files[i], list_of, " "); more = 0
        for (j = 1; j <= n; j++) if (!(list_of[j] in loaded)) more++
        verdict = total + more <= budget ? "run" : "left"
        if (verdict == "run") { for (j = 1; j <= n; j++) loaded[list_of[j]] = 1; total += more }
        print verdict "\t" sizes[i] "\t" specs[i] "\t" reason[i]
    }
}
