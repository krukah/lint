import Lean

namespace Style

/-- A file holds one type, and takes its name. -/
register_option
  linter.types : Bool := {
    defValue := true
    descr    := "one `structure`, `inductive` or `class` to a file, which is named for it"
  }

/-- The types a file declares, in order. Types declared mutually are one, under the first of them. -/
def
  declared
  :
    Lean.Elab.Command.CommandElabM (Array (Lean.Name × Lean.DeclarationRange))
  := do
    let env ← Lean.getEnv
    let mut out := #[]
    for (name, info) in env.constants.map₂.toList do
      let .inductInfo type := info | continue
      unless type.all.head? == some name do
        continue
      let some ranges ← Lean.findDeclarationRanges? name | continue
      out := out.push (name, ranges.selectionRange)
    return out.qsort fun former latter => former.2.pos.lt latter.2.pos

/-- The finding for each type a file named `file` should not hold: every one but its namesake, or but the first when
none is, and that one too if it is not named for the file. A private type counts, but alone it may serve a file named
for a function. -/
def
  typeFindings
    (file  : String)
    (types : List Lean.Name)
  :
    List (Lean.Name × String)
  :=
    let said := fun type => (Lean.privateToUserName? type).getD type
    match types.find? (fun type => type.getString! == file) <|> types.head? with
    | none       => []
    | some owner => types.filterMap fun type =>
      if type != owner then
        some (type, s!"types: `{said type}` goes in a file of its own; this one is `{said owner}`'s")
      else if type.getString! != file && !Lean.isPrivateName type then
        some (type, s!"types: name the file for its type, `{type.getString!}.lean`")
      else
        none

/-- The types linter, run once per file, at its end. -/
def
  typesLinter
  :
    Lean.Elab.Command.Linter
  where
    run :=
      Lean.withSetOptionIn fun stx => do
        unless Lean.Linter.getLinterValue linter.types (← Lean.Linter.getLinterOptions) do
          return
        unless stx.isOfKind ``Lean.Parser.Command.eoi do
          return
        let types ← declared
        let map ← Lean.getFileMap
        for (type, label) in typeFindings (← Lean.getMainModule).getString! (types.toList.map (·.1)) do
          let some (_, range) := types.find? fun other => other.1 == type | continue
          let node := Lean.Syntax.atom (.synthetic (map.ofPosition range.pos) (map.ofPosition range.endPos)) ""
          Lean.Linter.logLint linter.types node m!"{label}"

initialize Lean.Elab.Command.addLinter typesLinter

end Style
