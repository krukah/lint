import Lean

namespace Style

/-- Require `X.lean` beside every folder `X/` that holds a module. -/
register_option
  linter.layout : Bool := {
    defValue := true
    descr    := "require a sibling `X.lean` for every folder `X/`"
  }

/-- Whether `folder` is a Lake package root: it holds a `lakefile.toml` or a `lakefile.lean`. -/
def
  packageRoot
    (folder : System.FilePath)
  :
    BaseIO Bool
  := do
    return (← (folder / "lakefile.toml").pathExists) || (← (folder / "lakefile.lean").pathExists)

/-- The missing sibling `.lean` of the folder holding `file`; a folder at or under the package root needs none. -/
def
  orphaned
    (file : System.FilePath)
  :
    BaseIO (Option System.FilePath)
  := do
    let .ok path ← (IO.FS.realPath file).toBaseIO | return none
    let some folder  := path.parent   | return none
    let some package := folder.parent | return none
    let sibling := folder.withExtension "lean"
    if (← packageRoot folder) ||
      (← packageRoot package) ||
      (← sibling.pathExists)
    then
      return none
    else
      return some sibling

/-- The layout linter: one warning per file, at its end, when its folder has no sibling `.lean`. -/
def
  layout
  :
    Lean.Elab.Command.Linter
  where
    run :=
      Lean.withSetOptionIn fun stx => do
        unless Lean.Linter.getLinterValue linter.layout (← Lean.Linter.getLinterOptions) do
          return
        unless stx.isOfKind `Lean.Parser.Command.eoi do
          return
        let file ← System.FilePath.mk <$> Lean.getFileName
        if let some sibling ← orphaned file
        then
          Lean.Linter.logLint linter.layout stx m!"layout: missing {sibling}"

initialize Lean.Elab.Command.addLinter layout

end Style
