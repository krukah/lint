import Style.Page

namespace Style

/-- Reject a long form where the library has a short one, and names that hide what they assert. -/
register_option
  linter.pattern : Bool := {
    defValue := true
    descr    := "reject `by exact`, `¬ (a = b)`, `∀ x, x ∈ s → p` and `h`-style names"
  }

/-- `stx` without the parentheses around it. -/
partial def
  bare
    (stx : Lean.Syntax)
  :
    Lean.Syntax
  :=
    if stx.isOfKind ``Lean.Parser.Term.paren then bare stx[1] else stx

/-- A name that says nothing: `h`, `h1`, `h'`, `hx`, `h_le`. -/
def
  mute
    (name : String)
  :
    Bool
  :=
    let rest := (name.drop 1).toString
    name.startsWith "h" &&
    ((rest.all fun c => c.isDigit || c == '\'' || c == '_' || ('₀' ≤ c && c ≤ '₉')) ||
     (rest.length ≤ 2 && rest.front.isLower && (rest.drop 1).toString.all fun c => c.isDigit || c == '\'') ||
     rest.startsWith "_")

/-- The names a tactic binds: `intro` arguments, `obtain` patterns, `have` names. -/
def
  bound
    (tactic : Lean.Syntax)
  :
    Array Lean.Syntax
  :=
    if tactic.isOfKind ``Lean.Parser.Tactic.intro then
      tactic[1].getArgs.filter fun a => a.isIdent
    else if tactic.isOfKind ``Lean.Parser.Tactic.rcasesPat.one then
      #[tactic[0]]
    else if tactic.isOfKind ``Lean.Parser.Term.letId then
      #[tactic[0]]
    else
      #[]

/-- One finding for a pattern at `stx`, if any. -/
def
  pattern
    (stx : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    if stx.isOfKind ``Lean.Parser.Term.byTactic &&
      stx[1][0][0].getNumArgs == 1 &&
      stx[1][0][0][0].isOfKind ``Lean.Parser.Tactic.exact
    then
      #[(stx, "pattern: a proof that only applies lemmas is a term, not `by exact`")]
    else if stx.isOfKind `«term¬_» && (bare stx[1]).isOfKind `«term_=_» then
      #[(stx, "pattern: write `a ≠ b`, not `¬ (a = b)`")]
    else if stx.isOfKind ``Lean.Parser.Term.forall &&
      (bare stx[4]).isOfKind ``Lean.Parser.Term.arrow &&
      (bare (bare stx[4])[0]).isOfKind `«term_∈_» &&
      (stx[1].getArgs.any fun b => b.isIdent && b.getId == (bare (bare stx[4])[0])[0].getId)
    then
      #[(stx, "pattern: write `∀ x ∈ s, p`, not `∀ x, x ∈ s → p`")]
    else
      (bound stx).filterMap fun name =>
        if name.getId.toString == "h"
        then
          some (name, s!"pattern: name `{name.getId}` for what it asserts (`semipos`, `moved`), never `h`")
        else
          none

/-- Names anywhere that say nothing; a bare `h` may still be a row. -/
def
  muted
    (stx : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    if stx.isIdent && stx.getId.isAtomic && stx.getId.toString != "h" && mute stx.getId.toString
    then
      #[(stx, s!"pattern: name `{stx.getId}` for what it asserts, never `h`")]
    else
      #[]

/-- The pattern linter. -/
def
  patternLinter
  :
    Lean.Elab.Command.Linter
  where
    run :=
      Lean.withSetOptionIn fun stx => do
        unless Lean.Linter.getLinterValue linter.pattern (← Lean.Linter.getLinterOptions) do
          return
        let all := nodes stx
        report linter.pattern (all.flatMap pattern ++ all.flatMap muted)

initialize Lean.Elab.Command.addLinter patternLinter

end Style
