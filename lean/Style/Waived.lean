import Lean

namespace Style

/-- Why the linters that are off are off: `casing: the reason; header, layout: another`. -/
register_option
  linter.waived : String := {
    defValue := ""
    descr    := "the house linters that are off, with the reasons: `casing: the reason; header, layout: another`"
  }

/-- The house linters: every switch this package registers. -/
def
  linters
  :
    IO (List (Lean.Option Bool))
  := do
    let decls ← Lean.getOptionDecls
    return decls.foldr (init := []) fun name decl out =>
      match decl.defValue with
      | .ofBool on => if decl.declName.getRoot == `Style then { name := name, defValue := on } :: out else out
      | _          => out

/-- The linters `text` gives a reason for. -/
def
  waivers
    (text : String)
  :
    List String
  :=
    (text.splitOn ";").flatMap fun entry =>
      match entry.splitOn ":" with
      | names :: reason =>
        if (":".intercalate reason).trimAscii.isEmpty
        then
          []
        else
          (names.splitOn ",").map fun name => name.trimAscii.toString
      | [] => []

/-- The finding for each linter that is off without a reason, or has one and is on. -/
def
  waiverFindings
    (waived   : List String)
    (switches : List (String × Bool))
  :
    List String
  :=
    let idle := switches.filterMap fun (name, on) =>
      if on == waived.contains name then
        some <| if on
        then
          s!"waived: `{name}` is on; take it off `linter.waived`"
        else
          s!"waived: `{name}` is off without a reason; turn it on, or say why in `linter.waived`"
      else
        none
    let unknown := waived.filter fun name => !(switches.map (·.1)).contains name
    idle ++ unknown.map fun name => s!"waived: `{name}` is no house linter"

/-- The waiver linter, run once per file, at its end. It has no switch of its own. -/
def
  waivedLinter
  :
    Lean.Elab.Command.Linter
  where
    run := fun stx => do
      unless stx.isOfKind ``Lean.Parser.Command.eoi do
        return
      let options ← Lean.Linter.getLinterOptions
      let switches := (← linters).map fun option =>
        (option.name.getString!, Lean.Linter.getLinterValue option options)
      for label in waiverFindings (waivers (linter.waived.get options.toOptions)) switches do
        Lean.logWarningAt stx m!"{label}"

initialize Lean.Elab.Command.addLinter waivedLinter

end Style
