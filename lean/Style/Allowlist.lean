import Lean
import Style.Vocabulary

namespace Style

/-- Reject any syntax kind or token that is not on the allowlist in `Style.Vocabulary` or in the options below. -/
register_option
  linter.allowlist : Bool := {
    defValue := true
    descr    := "reject syntax kinds and tokens outside the allowlist"
  }

/-- Syntax kinds a package admits beyond `Style.kinds`, whitespace-separated. -/
register_option
  linter.allowlist.kinds : String := {
    defValue := ""
    descr    := "syntax kinds to admit beyond the house vocabulary, whitespace-separated, as `Name.toString` prints"
  }

/-- Tokens a package admits beyond `Style.atoms`, whitespace-separated. -/
register_option
  linter.allowlist.atoms : String := {
    defValue := ""
    descr    := "tokens to admit beyond the house vocabulary, whitespace-separated"
  }

/-- The words of `text`, split at whitespace. -/
def
  words
    (text : String)
  :
    List String
  :=
    ((text.map fun c => if c.isWhitespace then ' ' else c).splitOn " ").filter fun word => !word.isEmpty

/-- `base` with the words of `extra` added. -/
def
  widen
    (base  : Std.HashSet String)
    (extra : String)
  :
    Std.HashSet String
  :=
    match words extra with
    | []   => base
    | more => base.insertMany more

/-- Kinds that only group other syntax, so they carry no style of their own. -/
def
  structural
    (kind : Lean.Name)
  :
    Bool
  :=
    kind == Lean.nullKind ||
    kind == Lean.groupKind ||
    kind == Lean.choiceKind

/-- Kinds whose tokens are free text or numerals, so only the kind itself is checked. -/
def
  literal
    (kind : Lean.Name)
  :
    Bool
  :=
    kind == Lean.numLitKind ||
    kind == Lean.strLitKind ||
    kind == Lean.scientificLitKind ||
    kind == Lean.charLitKind ||
    kind == Lean.fieldIdxKind ||
    kind == `Lean.Parser.Command.commentBody

/-- Every node and token below `stx` that the allowlist does not admit, with its label. -/
partial def
  rejected
    (allowedKinds : Std.HashSet String)
    (allowedAtoms : Std.HashSet String)
    (stx          : Lean.Syntax)
    (out          : Array (Lean.Syntax × String))
  :
    Array (Lean.Syntax × String)
  :=
    match stx with
    | .node _ kind args =>
      let out :=
        if structural kind || allowedKinds.contains kind.toString
        then
          out
        else
          out.push (stx, s!"kind {kind}")
      if literal kind
      then
        out
      else
        args.foldl (fun acc arg => rejected allowedKinds allowedAtoms arg acc) out
    | .atom _ token =>
      if allowedAtoms.contains token
      then
        out
      else
        out.push (stx, s!"atom {token}")
    | _ =>
      out

/-- The allowlist linter: one warning per rejected kind or token per command. -/
def
  linter
  :
    Lean.Elab.Command.Linter
  where
    run :=
      Lean.withSetOptionIn fun stx => do
        let options ← Lean.Linter.getLinterOptions
        unless Lean.Linter.getLinterValue linter.allowlist options do
          return
        let allowedKinds := widen Style.kinds (linter.allowlist.kinds.get options.toOptions)
        let allowedAtoms := widen Style.atoms (linter.allowlist.atoms.get options.toOptions)
        let mut seen : Std.HashSet String := {}
        for (node, label) in rejected allowedKinds allowedAtoms stx #[] do
          unless seen.contains label do
            seen := seen.insert label
            let hint := ((Style.hints.get? label).map fun text => "; write " ++ text).getD ""
            Lean.Linter.logLint linter.allowlist node m!"allowlist: {label}{hint}"

initialize Lean.Elab.Command.addLinter linter

end Style
