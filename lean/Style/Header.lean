import Style.Page

namespace Style

/-- A file's namespace follows its path, and it holds no comments but docstrings and exercise hints. -/
register_option
  linter.header : Bool := {
    defValue := true
    descr    := "namespace by path; no comments but docstrings and `-- Exercise:` hints"
  }

/-- Whether `prefix` is a leading run of the components of `name`. -/
def
  leading
    (pre  : List String)
    (name : List String)
  :
    Bool
  :=
    pre.length ≤ name.length && name.take pre.length == pre

/-- Every finding in one file, by line. -/
def
  Page.header
    (page   : Page)
    (module : Lean.Name)
  :
    Array (Nat × String)
  := Id.run do
    let path := (module.components.drop 1).map toString
    let mut out := #[]
    let mut inside := false
    for (line, n) in page.lines.zipIdx do
      let trim := (line.dropWhile fun c => c == ' ').toString
      if trim.startsWith "/--" then
        inside := true
      if !inside && trim.startsWith "namespace " then
        let space := ((trim.drop 10).toString.splitOn ".")
        unless leading space path do
          out := out.push (n, s!"header: namespace {trim.drop 10} is not a prefix of the path {".".intercalate path}")
        unless (page.lines.getD (n + 1) "").isEmpty do
          out := out.push (n, "header: a blank line after `namespace`")
      if !inside && (line.splitOn "--").length > 1 && !trim.startsWith "-- Exercise: " then
        out := out.push (n, "header: no comments; a docstring above a declaration, or a `-- Exercise:` hint")
      if !inside && (line.splitOn "/-").length > (line.splitOn "/--").length then
        out := out.push (n, "header: no block comments")
      if inside && (line.splitOn "-/").length > 1 then
        inside := false
    return out

/-- The header linter, run once per file, at its end. -/
def
  headerLinter
  :
    Lean.Elab.Command.Linter
  where
    run :=
      Lean.withSetOptionIn fun stx => do
        unless Lean.Linter.getLinterValue linter.header (← Lean.Linter.getLinterOptions) do
          return
        unless stx.isOfKind ``Lean.Parser.Command.eoi do
          return
        let page ← page
        for (n, label) in page.header (← Lean.getMainModule) do
          let line := page.map.ofPosition { line := n + 1, column := 0 }
          Lean.Linter.logLint linter.header (Lean.Syntax.atom (.synthetic line line) "") m!"{label}"

initialize Lean.Elab.Command.addLinter headerLinter

end Style
