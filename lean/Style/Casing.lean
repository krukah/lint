import Style.Page

namespace Style

/-- Types and claims `UpperCamel`, other definitions `lowerCamel`, theorems start lower case. -/
register_option
  linter.casing : Bool := {
    defValue := true
    descr    := "case names by what they declare: types and claims upper, values and theorems lower"
  }

/-- Whether `name` starts upper case. -/
def
  upper
    (name : Lean.Name)
  :
    Bool
  :=
    match name with
    | .str _ s => s.front.isUpper
    | _        => false

/-- Whether `name` has an underscore. -/
def
  snake
    (name : Lean.Name)
  :
    Bool
  :=
    match name with
    | .str _ s => s.contains '_'
    | _        => false

/-- Whether a constant's type ends in a sort: it declares a type or a claim. -/
def
  sorted
    (name : Lean.Name)
  :
    Lean.Elab.Command.CommandElabM Bool
  := do
    let env ← Lean.getEnv
    let some info := env.find? name <|> env.find? (Lean.mkPrivateName env name) | return false
    Lean.Elab.Command.liftTermElabM <|
      Lean.Meta.forallTelescope info.type fun _ body => pure body.isSort

/-- The casing linter. -/
def
  casingLinter
  :
    Lean.Elab.Command.Linter
  where
    run :=
      Lean.withSetOptionIn fun stx => do
        unless Lean.Linter.getLinterValue linter.casing (← Lean.Linter.getLinterOptions) do
          return
        unless stx.isOfKind ``Lean.Parser.Command.declaration do
          return
        let decl := stx[1]
        let some id := decl.getArgs.find? fun a => a.isOfKind ``Lean.Parser.Command.declId | return
        let short := id[0].getId
        let full  := (← Lean.getCurrNamespace) ++ short
        let kind  := decl.getKind
        if kind == ``Lean.Parser.Command.theorem then
          if upper short then
            Lean.Linter.logLint linter.casing id m!"casing: a theorem starts lower case: the lowerCamel of its claim"
        else if kind == ``Lean.Parser.Command.structure || kind == ``Lean.Parser.Command.inductive then
          unless upper short && !snake short do
            Lean.Linter.logLint linter.casing id m!"casing: a type is UpperCamel"
        else if kind == ``Lean.Parser.Command.definition || kind == ``Lean.Parser.Command.abbrev then
          let claim ← sorted full
          if claim != upper short || snake short then
            Lean.Linter.logLint linter.casing id
              m!"casing: a definition of a type or claim is UpperCamel, any other lowerCamel"

initialize Lean.Elab.Command.addLinter casingLinter

end Style
