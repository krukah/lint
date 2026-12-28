import Lean

namespace Audit

/-- What a build says of each declaration: the module that holds it, and the modules that use it. -/
structure
  Census
  where
    homes    : Std.TreeMap String String := {}
    uses     : Std.HashMap String (Std.HashSet String) := {}
    unlinted : Std.TreeSet String := {}

/-- The declaration that `name` is part of, when the compiler made it (a match, a proof, an equation) or it is a
helper under a definition (`where go`, a derived instance's `decEq`). -/
partial def
  owner
    (env  : Lean.Environment)
    (name : Lean.Name)
  :
    Lean.Name
  :=
    let whole := name.getPrefix
    if whole.isAnonymous then
      name
    else
      match env.find? whole with
      | some (.defnInfo _) | some (.thmInfo _) | some (.opaqueInfo _) => owner env whole
      | _ =>
        if (Lean.declRangeExt.find? (level := .server) env name).isSome then name else owner env whole

/-- The modules that import `Style`, directly or not. -/
def
  linted
    (env : Lean.Environment)
  :
    Std.HashSet Lean.Name
  := Id.run do
    let mut out := Std.HashSet.ofList [`Style]
    for (name, data) in env.header.moduleNames.zip env.header.moduleData do
      if data.imports.any fun i => out.contains i.module then
        out := out.insert name
    return out

/-- Whether a declaration answers for being used and being private: not a field, a constructor or an instance. -/
def
  answers
    (env  : Lean.Environment)
    (name : Lean.Name)
  :
    Bool
  :=
    !(env.isProjectionFn name || env.isConstructor name || (name.toString.splitOn ".").any (·.startsWith "inst") ||
      Lean.isPrivateName name)

/-- What a module's source names: `#guard` and `#eval` leave no declaration behind, but the server's index sees them. -/
def
  named
    (module : Lean.Name)
  :
    IO (List Lean.Name)
  := do
    let some path ← (← Lean.searchPathRef.get).findWithExt "ilean" module | return []
    return (← Lean.Server.Ilean.load path).references.toList.filterMap fun (ident, _) =>
      match ident with
      | .const _ name => some name.toName
      | .fvar ..      => none

/-- The census with what one module holds and uses. A root, a `main` or a test, answers for nothing. -/
def
  Census.count
    (census : Census)
    (env    : Lean.Environment)
    (ours   : Lean.Name → Bool)
    (roots  : List Lean.Name)
    (module : Lean.Name)
    (data   : Lean.ModuleData)
  :
    IO Census
  := do
    let home := fun name => (env.getModuleIdxFor? name).map fun i => env.header.moduleNames[i.toNat]!
    let mut { homes, uses, .. } := census
    for name in ← named module do
      if (home name).any fun other => ours other && other != module then
        let used := (owner env name).toString
        uses := uses.insert used ((uses.getD used {}).insert module.toString)
    for info in data.constants do
      let name := info.name
      let self := owner env name
      if self == name && !roots.contains module && answers env name then
        homes := homes.insert name.toString module.toString
      for used in info.getUsedConstantsAsSet do
        let other := owner env used
        if other != self && (home used).any ours then
          uses := uses.insert other.toString ((uses.getD other.toString {}).insert module.toString)
    return { census with homes, uses }

/-- The census of all `roots` together. One environment holds what they import, so Mathlib is loaded once; the roots
stay out of it, since each has a `main`. -/
def
  census
    (ours  : Lean.Name → Bool)
    (roots : List Lean.Name)
  :
    IO Census
  := do
    let tops ← roots.mapM fun root => return (root, (← Lean.readModuleData (← Lean.findOLean root)).1)
    let env ← Lean.importModules (tops.toArray.flatMap (·.2.imports)) {}
    let reached := linted env
    let below := env.header.moduleNames.zip env.header.moduleData
    let mut out : Census := {}
    for (module, data) in below ++ tops.toArray.filter fun top => !env.header.moduleNames.contains top.1 do
      unless ours module do
        continue
      out ← out.count env ours roots module data
      unless data.imports.any fun i => reached.contains i.module do
        out := { out with unlinted := out.unlinted.insert module.toString }
    return out

end Audit

/-- `audit [--linted] PREFIXES ROOTS…`: what the build of `ROOTS` leaves unlinted, unused, or public with no use
outside its own file, in modules under one of the comma-separated `PREFIXES`. With `--linted`, only the first: in a
library of theorems, what nothing uses is the point. -/
def
  main
    (args : List String)
  :
    IO UInt32
  := do
    let (brief, args) := (args.head? == some "--linted", args.filter (· != "--linted"))
    let prefixes :: roots := args | throw <| IO.userError "usage: audit [--linted] PREFIXES ROOTS…"
    Lean.initSearchPath (← Lean.findSysroot)
    let ours := fun name : Lean.Name => (prefixes.splitOn ",").any fun pre => pre.toName.isPrefixOf name
    let census ← Audit.census ours (roots.map (·.toName))
    let mut findings := census.unlinted.toArray.map fun module => s!"unlinted: {module} never imports `Style`"
    unless brief do
      for (name, module) in census.homes do
        let users := census.uses.getD name {}
        if users.isEmpty then
          findings := findings.push s!"unused: {module}: `{name}`"
        else if users.all (· == module) then
          findings := findings.push s!"private: {module}: only this file uses `{name}`"
    for finding in findings do
      IO.println finding
    return if findings.isEmpty then 0 else 1
