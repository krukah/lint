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
