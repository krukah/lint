import Lean

namespace Style

/-- The file being linted: its positions and its lines. -/
structure
  Page
  where
    map   : Lean.FileMap
    lines : Array String

/-- The page of the file the command elaborator is in. -/
def
  page
  :
    Lean.Elab.Command.CommandElabM Page
  := do
    let map ← Lean.getFileMap
    return { map := map, lines := (map.source.splitOn "\n").toArray }

/-- How many spaces a line starts with. -/
def
  indent
    (line : String)
  :
    Nat
  :=
    (line.toList.takeWhile fun c => c == ' ').length

/-- Where `stx` starts, when it came from source. -/
def
  Page.place
    (page : Page)
    (stx  : Lean.Syntax)
  :
    Option Lean.Position
  :=
    stx.getPos?.map page.map.toPosition

/-- The column where `stx` starts, when it came from source. -/
def
  Page.column
    (page : Page)
    (stx  : Lean.Syntax)
  :
    Option Nat
  :=
    (page.place stx).map fun p => p.column

/-- How many spaces and focusing dots a line starts with. -/
def
  bullet
    (line : String)
  :
    Nat
  :=
    (line.toList.takeWhile fun c => c == ' ' || c == '·').length

/-- Whether `stx` is the first thing on its line, or the first after a focusing dot. -/
def
  Page.leads
    (page : Page)
    (stx  : Lean.Syntax)
  :
    Bool
  :=
    match page.place stx with
    | none   => true
    | some p =>
      let line := page.lines.getD (p.line - 1) ""
      p.column == indent line || p.column == bullet line

/-- Whether `stx` is the first thing on its line, at `column`. -/
def
  Page.leadsAt
    (page   : Page)
    (column : Nat)
    (stx    : Lean.Syntax)
  :
    Bool
  :=
    page.leads stx && (page.column stx).all fun c => c == column

/-- Whether `stx` is the last thing on its line. -/
def
  trails
    (stx : Lean.Syntax)
  :
    Bool
  :=
    match stx.getTrailing? with
    | none   => true
    | some s => s.toString.contains '\n'

/-- The source text `stx` spans, without its trailing whitespace. -/
def
  Page.text
    (page : Page)
    (stx  : Lean.Syntax)
  :
    String
  :=
    match stx.getPos?, stx.getTailPos? with
    | some start, some stop => { str := page.map.source, startPos := start, stopPos := stop : Substring.Raw }.toString
    | _,          _         => ""

/-- Whether all the given syntax starts in one column. -/
def
  Page.aligned
    (page : Page)
    (all  : Array Lean.Syntax)
  :
    Bool
  :=
    match (all.filterMap page.column).toList with
    | []          => true
    | first :: cs => cs.all fun c => c == first

/-- Every node below `stx`, `stx` included. -/
partial def
  nodes
    (stx : Lean.Syntax)
  :
    Array Lean.Syntax
  :=
    match stx with
    | .node _ _ args => args.foldl (fun acc arg => acc ++ nodes arg) #[stx]
    | _              => #[stx]

/-- Log each finding once per command, as a warning under `option`. -/
def
  report
    (option   : Lean.Option Bool)
    (findings : Array (Lean.Syntax × String))
  :
    Lean.Elab.Command.CommandElabM Unit
  := do
    for (node, label) in findings do
      Lean.Linter.logLint option node m!"{label}"

end Style
