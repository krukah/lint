import Style.Page

namespace Style

/-- No proof step repeats: three lines that recur in one file are a lemma to name. -/
register_option
  linter.repeats : Bool := {
    defValue := true
    descr    := "three proof lines that recur in one file"
  }

/-- Lines that carry no step of their own: punctuation, headers, binders, match arms, list entries, comments. -/
def
  stepless
    (line : String)
  :
    Bool
  :=
    [":", ":=", "by", "·", "]", ")", "where", "", "theorem", "def", "private theorem", "private def", "abbrev",
      "instance"].contains line ||
    ["end ", "namespace ", "@[", "(", "{", "[", "|", "/-", "#", "--", "import "].any (fun head : String => line.startsWith head) ||
    line.endsWith ","

/-- Each window of three steps that recurs, with the lines where it first and next starts. -/
def
  Page.repeats
    (page : Page)
  :
    Array (Nat × Nat)
  := Id.run do
    let steps := (page.lines.zipIdx.map fun (line, n) => ((line.trimAscii).toString, n)).filter fun (s, _) => !stepless s
    let mut first : Std.HashMap String Nat := {}
    let mut out := #[]
    for k in [0:steps.size - 2] do
      let window := (steps.extract k (k + 3)).map Prod.fst
      if 60 ≤ (window.map String.length).foldl (· + ·) 0 then
        let key := "\n".intercalate window.toList
        match first[key]? with
        | some n => out := out.push (n, steps[k]!.2)
        | none   => first := first.insert key steps[k]!.2
    return out

/-- The repeats linter, run once per file, at its end. -/
def
  repeatsLinter
  :
    Lean.Elab.Command.Linter
  where
    run :=
      Lean.withSetOptionIn fun stx => do
        unless Lean.Linter.getLinterValue linter.repeats (← Lean.Linter.getLinterOptions) do
          return
        unless stx.isOfKind ``Lean.Parser.Command.eoi do
          return
        let page ← page
        for (n, m) in page.repeats do
          let line := page.map.ofPosition { line := m + 1, column := 0 }
          Lean.Linter.logLint linter.repeats (Lean.Syntax.atom (.synthetic line line) "")
            m!"repeats: these three steps repeat line {n + 1}; name the lemma they prove"

initialize Lean.Elab.Command.addLinter repeatsLinter

end Style
