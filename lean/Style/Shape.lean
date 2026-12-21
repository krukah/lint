import Style.Page

namespace Style

/-- Lay out declarations vertically: keyword, name, binders, `:`, statement, `:=`, body, each in its column. -/
register_option
  linter.shape : Bool := {
    defValue := true
    descr    := "lay out declarations, variables, tactic blocks and lists one idea per line"
  }

/-- Binder kinds whose names sit before a `:`. -/
def
  named
    (kind : Lean.Name)
  :
    Bool
  :=
    kind == ``Lean.Parser.Term.explicitBinder ||
    kind == ``Lean.Parser.Term.implicitBinder ||
    kind == ``Lean.Parser.Term.strictImplicitBinder

/-- The `:` of a named binder. -/
def
  binderColon
    (binder : Lean.Syntax)
  :
    Option Lean.Syntax
  :=
    if named binder.getKind && binder[2].getNumArgs == 2 then some binder[2][0] else none

/-- Binders one per line at `column`, one name each, their `:` in one column. -/
def
  Page.binders
    (page    : Page)
    (column  : Nat)
    (binders : Array Lean.Syntax)
    (align   : Bool)
  :
    Array (Lean.Syntax × String)
  := Id.run do
    let mut out := #[]
    for binder in binders do
      unless page.leadsAt column binder do
        out := out.push (binder, s!"shape: each binder on its own line at column {column}")
      if named binder.getKind && binder[1].getNumArgs > 1 then
        out := out.push (binder, "shape: one name per binder")
    let colons := binders.filterMap binderColon
    unless !align || page.aligned colons do
      let column := (colons.filterMap page.column).foldl max 0
      for colon in colons.filter (fun c => page.column c != some column) do
        out := out.push (colon, s!"shape: align the `:` of the binders at column {column}")
    return out

/-- `stx` alone on its line at `column`. -/
def
  Page.alone
    (page   : Page)
    (column : Nat)
    (stx    : Lean.Syntax)
    (what   : String)
  :
    Array (Lean.Syntax × String)
  :=
    if page.leadsAt column stx && trails stx
    then
      #[]
    else
      #[(stx, s!"shape: {what} alone on its line at column {column}")]

/-- `stx` first on its line at `column`. -/
def
  Page.under
    (page   : Page)
    (column : Nat)
    (stx    : Lean.Syntax)
    (what   : String)
  :
    Array (Lean.Syntax × String)
  :=
    if page.leadsAt column stx then #[] else #[(stx, s!"shape: {what} starts its line at column {column}")]

/-- A signature: binders at 4, then `:` alone at 2, then the statement at 4. -/
def
  Page.signature
    (page   : Page)
    (column : Nat)
    (sig    : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    let spec := if sig[1].isOfKind ``Lean.Parser.Term.typeSpec then sig[1] else sig[1][0]
    let room := (page.column spec[1]).all fun c => 4 ≤ c
    page.binders column sig[0].getArgs true ++
    if spec.isOfKind ``Lean.Parser.Term.typeSpec
    then
      page.alone 2 spec[0] "`:`" ++
      if page.leads spec[1] && room then #[] else #[(spec[1], "shape: the statement starts its line at column 4")]
    else
      #[]

/-- A body: `:=` alone at 2, the value at 4, and a top-level `by` alone. -/
def
  Page.value
    (page  : Page)
    (value : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    page.alone 2 value[0] "`:=`" ++
    page.under 4 value[1] "the body" ++
    if value[1].isOfKind ``Lean.Parser.Term.byTactic && !trails value[1][0]
    then
      #[(value[1][0], "shape: `by` alone on its line")]
    else
      #[]

/-- Fields of a `where`: `where` alone at 2, each field at 4, their `sep` in one column. -/
def
  Page.fields
    (page   : Page)
    (keyword : Lean.Syntax)
    (fields : Array Lean.Syntax)
    (sep    : Lean.Syntax → Option Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    let seps   := fields.filterMap sep
    let column := (seps.filterMap page.column).foldl max 0
    page.alone 2 keyword "`where`" ++
    fields.flatMap (fun field => page.under 4 field "each field") ++
    if page.aligned seps
    then
      #[]
    else
      (seps.filter fun s => page.column s != some column).map fun s =>
        (s, s!"shape: align the fields at column {column}")

/-- The `:=` of a structure instance field. -/
def
  assignment
    (field : Lean.Syntax)
  :
    Option Lean.Syntax
  :=
    if field[1][0].getNumArgs == 0
    then
      (nodes field).find? (fun n => n.isOfKind ``Lean.Parser.Term.structInstFieldDef) |>.map fun n => n[0]
    else
      none

/-- The `:` of a structure field. -/
def
  fieldColon
    (field : Lean.Syntax)
  :
    Option Lean.Syntax
  :=
    (nodes field[2]).find? (fun n => n.isOfKind ``Lean.Parser.Term.typeSpec) |>.map fun n => n[0]

/-- One piece of a declaration, by its kind. -/
def
  Page.piece
    (page   : Page)
    (column : Nat)
    (piece  : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    match piece with
    | .node _ kind args =>
      if kind == ``Lean.Parser.Command.declId then
        page.alone 2 piece "the name"
      else if kind == ``Lean.Parser.Command.declSig || kind == ``Lean.Parser.Command.optDeclSig then
        page.signature column piece
      else if kind == ``Lean.Parser.Command.declValSimple then
        page.value piece
      else if kind == ``Lean.Parser.Command.whereStructInst then
        let fields := piece[1][0].getArgs.filter fun f => f.isOfKind ``Lean.Parser.Term.structInstField
        page.fields args[0]! fields assignment
      else if kind == Lean.nullKind && (args[0]?.any fun a => a.isAtom && a.getAtomVal == "where") then
        if args.size > 2
        then
          page.fields args[0]! piece[2][0].getArgs fieldColon
        else
          page.alone 2 args[0]! "`where`"
      else if kind == Lean.nullKind && (args.all fun a => a.isOfKind ``Lean.Parser.Command.ctor) then
        args.flatMap fun ctor => page.under 2 ctor "each constructor"
      else
        #[]
    | _ =>
      #[]

/-- A declaration: the keyword alone at the margin, then each piece in its column. -/
def
  Page.declaration
    (page : Page)
    (decl : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    let keyword := (decl.getHead?).getD decl
    let margin  := (page.place keyword).all fun p => indent (page.lines.getD (p.line - 1) "") == 0
    (if margin && trails keyword then #[] else #[(keyword, "shape: the keyword alone on its line at the margin")]) ++
    let column  := if decl.getArgs.any (fun a => a.isOfKind ``Lean.Parser.Command.declId) then 4 else 2
    decl.getArgs.flatMap (page.piece column) ++
    if ((page.text decl).splitOn "\n\n").length == 1
    then
      #[]
    else
      #[(decl, "shape: no blank lines inside a declaration")]

/-- Attributes on their own line, above the keyword. -/
def
  attributes
    (modifiers : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    match modifiers[1].getArgs with
    | #[attrs] => if trails attrs then #[] else #[(attrs, "shape: attributes alone on their line")]
    | _        => #[]

/-- A `variable` command: the keyword alone, then one binder per line at 2. -/
def
  Page.variables
    (page : Page)
    (stx  : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    (if trails stx[1] then #[] else #[(stx[1], "shape: `variable` alone on its line")]) ++
    page.binders 2 stx[2].getArgs false

/-- Several tactics in a block: one per line, in one column. -/
def
  Page.tactics
    (page : Page)
    (seq  : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    let tactics := seq[0].getArgs.filter fun t => !(t.isOfKind Lean.nullKind) && !t.isAtom
    let first   := tactics[0]!
    let margin  := (page.place first).map (fun p => bullet (page.lines.getD (p.line - 1) "")) |>.getD 0
    let column  := if page.leads first then (page.column first).getD 0 else margin + 2
    if tactics.size ≤ 1 then
      #[]
    else
      (tactics.filter fun t => !page.leads t).map (fun t => (t, s!"shape: one tactic per line at column {column}")) ++
      (tactics.filter fun t => page.leads t && page.column t != some column).map fun t =>
        (t, s!"shape: tactics of one block in one column at column {column}")

/-- Whether a bracketed list is a tactic's, not a term `[a, b]`. -/
def
  tacticList
    (list : Lean.Syntax)
  :
    Bool
  :=
    !list.isOfKind `«term[_]»

/-- The most entries a tactic's list (`rw [..]`, `simp only [..]`) may hold on one line. -/
def
  listWidth
  :
    Nat
  :=
    4

/-- A bracketed list across lines: `[` ends its line, each entry starts one, `]` starts its own. A tactic's list of
more than `listWidth` entries is across lines. -/
def
  Page.list
    (page : Page)
    (list : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    let entries := list[1].getArgs.filter fun e => !(e.isAtom && e.getAtomVal == ",")
    let margin  := (page.place list[0]).map (fun p => bullet (page.lines.getD (p.line - 1) "")) |>.getD 0
    let first   := (entries[0]?.filter page.leads).bind page.column |>.getD (margin + 2)
    if !(page.text list).contains '\n' && !(tacticList list && listWidth < entries.size)
    then
      #[]
    else
      (if trails list[0] then #[] else #[(list[0], s!"shape: `[` ends its line, entries at column {margin + 2}")]) ++
      (entries.filter fun e => !page.leads e).map (fun e =>
        (e, s!"shape: one list entry per line at column {first}")) ++
      if page.leads list[2] then #[] else #[(list[2], s!"shape: `]` starts its line at column {margin}")]

/-- Whether `stx` is `[ entries ]`. -/
def
  bracketed
    (stx : Lean.Syntax)
  :
    Bool
  :=
    stx.getNumArgs == 3 &&
    stx[0].isAtom && stx[0].getAtomVal == "[" &&
    stx[2].isAtom && stx[2].getAtomVal == "]"

/-- The most tactics one declaration may take before a lemma is missing. -/
def
  budget
  :
    Nat
  :=
    14

/-- Every tactic below `stx`. -/
def
  tacticCount
    (stx : Lean.Syntax)
  :
    Nat
  :=
    ((nodes stx).filter fun n => n.isOfKind ``Lean.Parser.Tactic.tacticSeq1Indented).foldl
      (fun total seq => total + (seq[0].getArgs.filter fun t => !(t.isOfKind Lean.nullKind) && !t.isAtom).size) 0

/-- A declaration within the tactic budget. -/
def
  thrifty
    (decl : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    let count := tacticCount decl
    if count ≤ budget then #[] else #[(decl, s!"shape: {count} tactics; past {budget} a lemma is missing")]

/-- A claim wider than this breaks across lines. -/
def
  claimWidth
  :
    Nat
  :=
    72

/-- How many columns `text` takes when every run of whitespace is one space. -/
def
  flatWidth
    (text : String)
  :
    Nat
  :=
    (text.toList.foldl (fun (total, space) c =>
      if c.isWhitespace then (total + (if space then 0 else 1), true) else (total + 1, false)) (0, false)).1

/-- The relations a claim breaks at. -/
def
  relation
    (claim : Lean.Syntax)
  :
    Option Lean.Syntax
  :=
    if claim.getNumArgs == 3 && claim[1].isAtom && ["=", "≠", "<", "≤", ">", "≥", "↔", "∣", "⊆"].contains claim[1].getAtomVal
    then some claim[1] else none

/-- A `have` with a long claim: the claim starts its own line, 4 in from the `have`, and breaks at its relation. -/
def
  Page.claim
    (page   : Page)
    (tactic : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    let decl := tactic[2][0]
    let spec := decl[2][0]
    let have_ := (page.column tactic).getD 0
    if !(decl.isOfKind ``Lean.Parser.Term.letIdDecl && spec.isOfKind ``Lean.Parser.Term.typeSpec) ||
       flatWidth (page.text spec[1]) ≤ claimWidth
    then
      #[]
    else
      (if page.leadsAt (have_ + 4) spec[1] then #[] else
        #[(spec[1], s!"shape: a long claim starts its line at column {have_ + 4}")]) ++
      match relation spec[1] with
      | some rel =>
        if page.leadsAt (have_ + 6) rel then #[] else
          #[(rel, s!"shape: the relation of a long claim starts its line at column {have_ + 6}")]
      | none     => #[]

/-- Every shape finding in one command. -/
def
  Page.shape
    (page : Page)
    (stx  : Lean.Syntax)
  :
    Array (Lean.Syntax × String)
  :=
    (if stx.isOfKind ``Lean.Parser.Command.declaration
     then attributes stx[0] ++ page.declaration stx[1] ++ thrifty stx
     else #[]) ++
    (if stx.isOfKind ``Lean.Parser.Command.variable then page.variables stx else #[]) ++
    (nodes stx).flatMap fun n =>
      if n.isOfKind ``Lean.Parser.Tactic.tacticSeq1Indented then page.tactics n
      else if n.isOfKind ``Lean.Parser.Tactic.tacticHave__ then page.claim n
      else if bracketed n then page.list n
      else #[]

/-- The shape linter. -/
def
  shapeLinter
  :
    Lean.Elab.Command.Linter
  where
    run :=
      Lean.withSetOptionIn fun stx => do
        unless Lean.Linter.getLinterValue linter.shape (← Lean.Linter.getLinterOptions) do
          return
        report linter.shape ((← page).shape stx)

initialize Lean.Elab.Command.addLinter shapeLinter

end Style
