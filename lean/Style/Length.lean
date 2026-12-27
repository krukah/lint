import Style.Page

namespace Style

/-- A file stays short: past `linter.length.limit` lines it is two modules, a definition and what builds on it. -/
register_option
  linter.length : Bool := {
    defValue := true
    descr    := "files past `linter.length.limit` lines, except the shrinking list `linter.length.long`"
  }

/-- The most lines a file holds. -/
register_option
  linter.length.limit : Nat := {
    defValue := 150
    descr    := "the most lines a file holds"
  }

/-- Modules already past the limit, comma-separated. The list only shrinks: carve one, then take it off. -/
register_option
  linter.length.long : String := {
    defValue := ""
    descr    := "modules already past `linter.length.limit`, comma-separated; the list only shrinks"
  }

/-- The module names in a list separated by commas or whitespace. -/
def
  moduleNames
    (text : String)
  :
    List Lean.Name
  :=
    ((text.map fun c => if c.isWhitespace then ',' else c).splitOn ",").filterMap fun name =>
      if name.isEmpty then none else some name.toName

/-- The finding for a module of `lines` lines, if any, given the modules already `long` and the `limit`. -/
def
  lengthFinding
    (long   : List Lean.Name)
    (limit  : Nat)
    (module : Lean.Name)
    (lines  : Nat)
  :
    Option String
  :=
    if long.contains module then
      if lines ≤ limit
      then
        some s!"length: {module} fits in {limit} lines; take it off `linter.length.long`"
      else
        none
    else if limit < lines then
      some s!"length: {lines} lines; past {limit}, carve what builds on the definition into `X/`"
    else
      none

/-- The length linter, run once per file, at its end. A file of imports alone may be any length. -/
def
  lengthLinter
  :
    Lean.Elab.Command.Linter
  where
    run :=
      Lean.withSetOptionIn fun stx => do
        let options ← Lean.Linter.getLinterOptions
        unless Lean.Linter.getLinterValue linter.length options do
          return
        unless stx.isOfKind ``Lean.Parser.Command.eoi do
          return
        let page ← page
        if page.lines.all fun line => line.isEmpty || line.startsWith "import " then
          return
        let lines := (page.lines.toList.reverse.dropWhile String.isEmpty).length
        let long  := moduleNames (linter.length.long.get options.toOptions)
        let limit := linter.length.limit.get options.toOptions
        if let some label := lengthFinding long limit (← Lean.getMainModule) lines
        then
          Lean.Linter.logLint linter.length stx m!"{label}"

initialize Lean.Elab.Command.addLinter lengthLinter

end Style
