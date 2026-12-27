import Style

#guard
  Style.moduleNames " Pkg.Long.One,Pkg.Long.Two ,\n  Pkg.Three " == [`Pkg.Long.One, `Pkg.Long.Two, `Pkg.Three]

#guard
  Style.moduleNames "" == []

#guard
  Style.lengthFinding [] 150 `Pkg.Short 150 == none

#guard
  Style.lengthFinding [] 150 `Pkg.Big 151 ==
    some "length: 151 lines; past 150, carve what builds on the definition into `X/`"

#guard
  Style.lengthFinding [`Pkg.Big] 150 `Pkg.Big 400 == none

#guard
  Style.lengthFinding [`Pkg.Big] 150 `Pkg.Big 120 ==
    some "length: Pkg.Big fits in 150 lines; take it off `linter.length.long`"

#guard
  Style.lengthFinding [] 100 `Pkg.Mid 120 ==
    some "length: 120 lines; past 100, carve what builds on the definition into `X/`"

#guard
  Style.words "  rcases\n rintro  " == ["rcases", "rintro"]

#guard_msgs in
set_option linter.allowlist true in
set_option linter.allowlist.atoms "rcases" in
set_option linter.allowlist.kinds "Lean.Parser.Tactic.rcases" in
theorem
  probe_widened
    (pair : Nat × Nat)
  :
    pair = pair
  :=
    by
    rcases pair with ⟨a, b⟩
    rfl

#guard
  Style.typeFindings "Tree" [`Game.Tree] == []

#guard
  Style.typeFindings "Tree" [] == []

#guard
  Style.typeFindings "Tree" [`Plan, `Game.Tree] ==
    [(`Plan, "types: `Plan` goes in a file of its own; this one is `Game.Tree`'s")]

#guard
  Style.typeFindings "Depth" [`Edge, `Phase] == [
    (`Edge,  "types: name the file for its type, `Edge.lean`"),
    (`Phase, "types: `Phase` goes in a file of its own; this one is `Edge`'s")
  ]

#guard
  Style.typeFindings "Teach" [Lean.mkPrivateNameCore `Solver.Tree.Teach `Reach] == []

#guard
  Style.waivers "allowlist: words of proofs, not programs;\n header, layout: a folder is a group; casing:; shape" ==
    ["allowlist", "header", "layout"]

#guard
  Style.waiverFindings ["header"] [("header", false), ("casing", true)] == []

#guard
  Style.waiverFindings [] [("casing", false)] ==
    ["waived: `casing` is off without a reason; turn it on, or say why in `linter.waived`"]

#guard
  Style.waiverFindings ["casing", "cassing"] [("casing", true)] ==
    ["waived: `casing` is on; take it off `linter.waived`", "waived: `cassing` is no house linter"]

#eval do
  let names := (← Style.linters).map fun option : Lean.Option Bool => option.name.getString!
  for name in ["allowlist", "casing", "header", "layout", "length", "pattern", "repeats", "shape", "types"] do
    unless names.contains name do
      throw <| IO.userError s!"{name} is missing from {names}"
