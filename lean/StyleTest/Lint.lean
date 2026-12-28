import Style

/-- warning: allowlist: atom rcases; write `obtain ⟨a, b⟩ :=` -/
#guard_msgs (substring := true) in
set_option linter.allowlist true in
theorem
  probe_allowlist
    (pair : Nat × Nat)
  :
    pair = pair
  :=
    by
    rcases pair with ⟨a, b⟩
    rfl

#guard_msgs in
set_option linter.allowlist true in
set_option linter.shape true in
set_option linter.pattern true in
set_option linter.casing true in
/-- A clean declaration draws no warning. -/
theorem
  probe_clean
    (left  : Nat)
    {right : Nat}
    (moved : left ≠ right)
  :
    right ≠ left
  :=
    by
    rw [
      ne_comm
    ]
    exact moved

/-- warning: shape: the name alone on its line at column 2 -/
#guard_msgs (substring := true) in
set_option linter.shape true in
theorem probe_keyword
    (left : Nat)
  :
    left = left
  :=
    rfl

/-- warning: shape: each binder on its own line at column 4 -/
#guard_msgs (substring := true) in
set_option linter.shape true in
theorem
  probe_binders
    (left : Nat) (right : Nat)
  :
    left + right = left + right
  :=
    rfl

/-- warning: shape: one name per binder -/
#guard_msgs (substring := true) in
set_option linter.shape true in
theorem
  probe_grouped
    (left right : Nat)
  :
    left + right = left + right
  :=
    rfl

/-- warning: shape: align the `:` of the binders -/
#guard_msgs (substring := true) in
set_option linter.shape true in
theorem
  probe_align
    (left : Nat)
    (right : Nat)
  :
    left + right = left + right
  :=
    rfl

/-- warning: shape: `:=` alone on its line at column 2 -/
#guard_msgs (substring := true) in
set_option linter.shape true in
theorem
  probe_value
    (left : Nat)
  :
    left = left := rfl

/-- warning: shape: `by` alone on its line -/
#guard_msgs (substring := true) in
set_option linter.shape true in
theorem
  probe_by
    (left : Nat)
  :
    left = left
  :=
    by rfl

/-- warning: shape: one tactic per line -/
#guard_msgs (substring := true) in
set_option linter.shape true in
theorem
  probe_tactics
    (left : Nat)
  :
    left + 0 = left
  :=
    by
    rw [Nat.add_zero]; rfl

/-- warning: shape: `[` ends its line, entries at column 6 -/
#guard_msgs (substring := true) in
set_option linter.shape true in
theorem
  probe_list
    (left : Nat)
  :
    left + 0 = left
  :=
    by
    rw [Nat.add_zero,
      Nat.zero_add]

/-- warning: shape: no blank lines inside a declaration -/
#guard_msgs (substring := true) in
set_option linter.shape true in
theorem
  probe_blank
    (left : Nat)
  :
    left = left

  :=
    rfl

/-- warning: shape: attributes alone on their line -/
#guard_msgs (substring := true) in
set_option linter.shape true in
@[simp] theorem
  probe_attributes
  :
    0 = 0
  :=
    rfl

/-- warning: pattern: a proof that only applies lemmas is a term, not `by exact` -/
#guard_msgs (substring := true) in
set_option linter.pattern true in
theorem
  probe_exact
    (left : Nat)
  :
    left = left
  :=
    by
    exact rfl

/-- warning: pattern: write `a ≠ b`, not `¬ (a = b)` -/
#guard_msgs (substring := true) in
set_option linter.pattern true in
theorem
  probe_not
    (left : Nat)
  :
    ¬ (left = left + 1)
  :=
    Nat.ne_of_lt (Nat.lt_succ_self left)

/-- warning: pattern: write `∀ x ∈ s, p`, not `∀ x, x ∈ s → p` -/
#guard_msgs (substring := true) in
set_option linter.pattern true in
theorem
  probe_forall
    (all : List Nat)
  :
    ∀ n, n ∈ all → n ∈ all
  :=
    fun _ mem => mem

/-- warning: pattern: name `h` for what it asserts (`semipos`, `moved`), never `h` -/
#guard_msgs (substring := true) in
set_option linter.pattern true in
theorem
  probe_intro
    (left : Nat)
  :
    left = left → left = left
  :=
    by
    intro h
    exact h

/-- warning: pattern: name `h1` for what it asserts, never `h` -/
#guard_msgs (substring := true) in
set_option linter.pattern true in
theorem
  probe_mute
    (h1 : 0 = 0)
  :
    0 = 0
  :=
    h1

/-- warning: casing: a definition of a type or claim is UpperCamel, any other lowerCamel -/
#guard_msgs (substring := true) in
set_option linter.casing true in
def
  Twice
    (left : Nat)
  :
    Nat
  :=
    2 * left

/-- warning: casing: a definition of a type or claim is UpperCamel, any other lowerCamel -/
#guard_msgs (substring := true) in
set_option linter.casing true in
def
  positive
    (left : Nat)
  :
    Prop
  :=
    0 < left

/-- warning: casing: a theorem starts lower case: the lowerCamel of its claim -/
#guard_msgs (substring := true) in
set_option linter.casing true in
theorem
  Probe_casing
  :
    0 = 0
  :=
    rfl

/-- warning: shape: 15 tactics; past 14 a lemma is missing -/
#guard_msgs (substring := true) in
set_option linter.shape true in
theorem
  probe_budget
  :
    0 = 0
  :=
    by
    skip
    skip
    skip
    skip
    skip
    skip
    skip
    skip
    skip
    skip
    skip
    skip
    skip
    skip
    rfl

#guard
  (Style.Page.header
    { map := default, lines := #["import Pkg", "namespace Regret", "", "-- a note"] }
    `Pkg.Form.Mass).map Prod.snd ==
  #["header: namespace Regret is not a prefix of the path Form.Mass",
    "header: no comments; a docstring above a declaration, or a `-- Exercise:` hint"]

#guard_msgs in
set_option linter.casing true in
/-- A private claim is `UpperCamel` like any other. -/
private def
  Hidden
    (left : Nat)
  :
    Prop
  :=
    left = left

/-- warning: casing: a definition of a type or claim is UpperCamel, any other lowerCamel -/
#guard_msgs (substring := true) in
set_option linter.casing true in
private def
  hidden
    (left : Nat)
  :
    Prop
  :=
    left = left
