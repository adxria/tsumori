//! Data model and every state transition the app can make.
//!
//! All times are Unix epoch milliseconds (UTC). Day boundaries and other
//! calendar concerns are the interface's job, so the core never has to
//! reason about time zones.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub const SCHEMA_VERSION: u32 = 1;

/// Entries shorter than this are treated as accidental clicks and dropped.
const MIN_ENTRY_MS: i64 = 1_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Context {
    pub id: String,
    pub name: String,
    pub color: String,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub order: f64,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub created: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    #[serde(default)]
    pub context: Option<String>,
    pub start: i64,
    pub end: i64,
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Running {
    #[serde(default)]
    pub context: Option<String>,
    pub start: i64,
    #[serde(default)]
    pub note: String,
}

/// A break in progress.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rest {
    pub start: i64,
    pub end: i64,
    #[serde(default)]
    pub resume_context: Option<String>,
    #[serde(default)]
    pub had_timer: bool,
}

/// The most recent finished break, used to offer "pick up where you left off".
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastBreak {
    pub end: i64,
    #[serde(default)]
    pub resume_context: Option<String>,
    #[serde(default)]
    pub had_timer: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Break length as a percentage of focused time.
    pub break_percent: u32,
    pub focus_enabled: bool,
    pub close_to_tray: bool,
    /// 0 = Sunday, 1 = Monday.
    pub week_start: u8,
    pub sound: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            break_percent: 20,
            focus_enabled: true,
            close_to_tray: true,
            week_start: 1,
            sound: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Data {
    pub version: u32,
    pub contexts: Vec<Context>,
    pub entries: Vec<Entry>,
    pub running: Option<Running>,
    pub rest: Option<Rest>,
    pub last_break: Option<LastBreak>,
    pub settings: Settings,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            version: SCHEMA_VERSION,
            contexts: Vec::new(),
            entries: Vec::new(),
            running: None,
            rest: None,
            last_break: None,
            settings: Settings::default(),
        }
    }
}

pub type Result<T> = std::result::Result<T, String>;

fn new_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

fn clean_name(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("A context needs a name.".into());
    }
    Ok(name.chars().take(80).collect())
}

impl Data {
    // ----- lookups -------------------------------------------------------

    pub fn context(&self, id: &str) -> Option<&Context> {
        self.contexts.iter().find(|c| c.id == id)
    }

    fn context_mut(&mut self, id: &str) -> Result<&mut Context> {
        self.contexts
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or_else(|| "That context no longer exists.".to_string())
    }

    fn ensure_context(&self, id: &Option<String>) -> Result<()> {
        match id {
            Some(id) if self.context(id).is_none() => Err("That context no longer exists.".into()),
            _ => Ok(()),
        }
    }

    /// Every context below `id`, at any depth.
    pub fn descendants(&self, id: &str) -> HashSet<String> {
        let mut children: HashMap<&str, Vec<&str>> = HashMap::new();
        for c in &self.contexts {
            if let Some(p) = &c.parent {
                children.entry(p.as_str()).or_default().push(c.id.as_str());
            }
        }
        let mut out = HashSet::new();
        let mut stack = vec![id];
        while let Some(cur) = stack.pop() {
            if let Some(kids) = children.get(cur) {
                for k in kids {
                    if out.insert(k.to_string()) {
                        stack.push(k);
                    }
                }
            }
        }
        out
    }

    /// Full path such as "Motion / After Effects / Learning".
    pub fn path(&self, id: &str) -> String {
        let mut parts = Vec::new();
        let mut cur = self.context(id);
        let mut guard = 0;
        while let Some(c) = cur {
            parts.push(c.name.clone());
            cur = c.parent.as_deref().and_then(|p| self.context(p));
            guard += 1;
            if guard > 256 {
                break;
            }
        }
        parts.reverse();
        parts.join(" / ")
    }

    fn next_order(&self, parent: &Option<String>) -> f64 {
        self.contexts
            .iter()
            .filter(|c| &c.parent == parent)
            .map(|c| c.order)
            .fold(0.0, f64::max)
            + 1.0
    }

    fn renumber_siblings(&mut self, parent: &Option<String>) {
        let mut sibs: Vec<(f64, usize)> = self
            .contexts
            .iter()
            .enumerate()
            .filter(|(_, c)| &c.parent == parent)
            .map(|(i, c)| (c.order, i))
            .collect();
        sibs.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        for (n, (_, i)) in sibs.into_iter().enumerate() {
            self.contexts[i].order = (n + 1) as f64;
        }
    }

    // ----- timer ---------------------------------------------------------

    pub fn start(&mut self, context: Option<String>, note: String, now: i64) -> Result<()> {
        self.ensure_context(&context)?;
        self.stop(now);
        self.finish_rest(now);
        self.running = Some(Running { context, start: now, note });
        Ok(())
    }

    /// Stops the running timer and records it. Returns the new entry's id.
    pub fn stop(&mut self, now: i64) -> Option<String> {
        let run = self.running.take()?;
        let end = now.max(run.start);
        if end - run.start < MIN_ENTRY_MS {
            return None;
        }
        let id = new_id();
        self.entries.push(Entry {
            id: id.clone(),
            context: run.context,
            start: run.start,
            end,
            note: run.note,
        });
        Some(id)
    }

    pub fn update_running(
        &mut self,
        context: Option<String>,
        start: i64,
        note: String,
        now: i64,
    ) -> Result<()> {
        self.ensure_context(&context)?;
        let run = self.running.as_mut().ok_or("Nothing is being tracked.")?;
        if start > now {
            return Err("The timer can't start in the future.".into());
        }
        run.context = context;
        run.start = start;
        run.note = note;
        Ok(())
    }

    /// Context of the most recent activity, used by "resume" in the tray.
    pub fn last_context(&self) -> Option<String> {
        if let Some(r) = &self.running {
            return r.context.clone();
        }
        self.entries
            .iter()
            .max_by_key(|e| e.end)
            .and_then(|e| e.context.clone())
    }

    // ----- breaks --------------------------------------------------------

    pub fn start_break(&mut self, duration_ms: i64, now: i64) -> Result<()> {
        if duration_ms < 1_000 {
            return Err("There's no break time to take yet.".into());
        }
        let had_timer = self.running.is_some();
        let resume_context = self.running.as_ref().and_then(|r| r.context.clone());
        self.stop(now);
        self.rest = Some(Rest {
            start: now,
            end: now + duration_ms,
            resume_context,
            had_timer,
        });
        Ok(())
    }

    /// Ends the break (early or on time). Returns true if one was running.
    pub fn finish_rest(&mut self, now: i64) -> bool {
        match self.rest.take() {
            Some(rest) => {
                self.last_break = Some(LastBreak {
                    end: now.min(rest.end).max(rest.start),
                    resume_context: rest.resume_context,
                    had_timer: rest.had_timer,
                });
                true
            }
            None => false,
        }
    }

    // ----- contexts ------------------------------------------------------

    pub fn create_context(
        &mut self,
        name: &str,
        color: &str,
        parent: Option<String>,
        now: i64,
    ) -> Result<String> {
        self.ensure_context(&parent)?;
        let id = new_id();
        let order = self.next_order(&parent);
        self.contexts.push(Context {
            id: id.clone(),
            name: clean_name(name)?,
            color: color.to_string(),
            parent,
            order,
            collapsed: false,
            created: now,
        });
        Ok(id)
    }

    pub fn update_context(&mut self, id: &str, name: &str, color: &str) -> Result<()> {
        let name = clean_name(name)?;
        let c = self.context_mut(id)?;
        c.name = name;
        c.color = color.to_string();
        Ok(())
    }

    pub fn set_collapsed(&mut self, id: &str, collapsed: bool) -> Result<()> {
        self.context_mut(id)?.collapsed = collapsed;
        Ok(())
    }

    /// Moves `id` under `parent`. With `before`, it is placed just ahead of
    /// that sibling; otherwise it goes last.
    pub fn move_context(
        &mut self,
        id: &str,
        parent: Option<String>,
        before: Option<String>,
    ) -> Result<()> {
        self.ensure_context(&parent)?;
        if let Some(p) = &parent {
            if p == id || self.descendants(id).contains(p) {
                return Err("A context can't be moved inside itself.".into());
            }
        }
        let old_parent = self.context(id).ok_or("That context no longer exists.")?.parent.clone();
        let order = match before.as_deref().and_then(|b| self.context(b)) {
            Some(b) if b.parent == parent && b.id != id => b.order - 0.5,
            _ => self.next_order(&parent),
        };
        {
            let c = self.context_mut(id)?;
            c.parent = parent.clone();
            c.order = order;
        }
        self.renumber_siblings(&parent);
        if old_parent != parent {
            self.renumber_siblings(&old_parent);
        }
        Ok(())
    }

    /// Deletes a context.
    ///
    /// With `keep_time`, its subcontexts and tracked time move up to its
    /// parent (or to "no context" at the top level), so every total above it
    /// stays exactly the same. Without it, the whole branch and all of its
    /// time are removed.
    pub fn delete_context(&mut self, id: &str, keep_time: bool) -> Result<()> {
        let parent = self.context(id).ok_or("That context no longer exists.")?.parent.clone();
        let doomed: HashSet<String> = if keep_time {
            HashSet::from([id.to_string()])
        } else {
            let mut d = self.descendants(id);
            d.insert(id.to_string());
            d
        };

        if keep_time {
            let base = self.next_order(&parent);
            for c in self.contexts.iter_mut() {
                if c.parent.as_deref() == Some(id) {
                    c.parent = parent.clone();
                    c.order += base;
                }
            }
            for e in self.entries.iter_mut() {
                if e.context.as_deref() == Some(id) {
                    e.context = parent.clone();
                }
            }
            if let Some(r) = self.running.as_mut() {
                if r.context.as_deref() == Some(id) {
                    r.context = parent.clone();
                }
            }
        } else {
            self.entries
                .retain(|e| !e.context.as_ref().is_some_and(|c| doomed.contains(c)));
            if self
                .running
                .as_ref()
                .is_some_and(|r| r.context.as_ref().is_some_and(|c| doomed.contains(c)))
            {
                self.running = None;
            }
        }

        let replacement = if keep_time { parent.clone() } else { None };
        if let Some(rest) = self.rest.as_mut() {
            if rest.resume_context.as_ref().is_some_and(|c| doomed.contains(c)) {
                rest.resume_context = replacement.clone();
            }
        }
        if let Some(lb) = self.last_break.as_mut() {
            if lb.resume_context.as_ref().is_some_and(|c| doomed.contains(c)) {
                lb.resume_context = replacement;
            }
        }

        self.contexts.retain(|c| !doomed.contains(&c.id));
        self.renumber_siblings(&parent);
        Ok(())
    }

    // ----- entries -------------------------------------------------------

    fn check_span(start: i64, end: i64) -> Result<()> {
        if end <= start {
            return Err("An entry has to end after it starts.".into());
        }
        if end - start > 7 * 24 * 3_600_000 {
            return Err("An entry can't be longer than a week.".into());
        }
        Ok(())
    }

    pub fn add_entry(
        &mut self,
        context: Option<String>,
        start: i64,
        end: i64,
        note: String,
    ) -> Result<String> {
        self.ensure_context(&context)?;
        Self::check_span(start, end)?;
        let id = new_id();
        self.entries.push(Entry { id: id.clone(), context, start, end, note });
        Ok(id)
    }

    pub fn update_entry(
        &mut self,
        id: &str,
        context: Option<String>,
        start: i64,
        end: i64,
        note: String,
    ) -> Result<()> {
        self.ensure_context(&context)?;
        Self::check_span(start, end)?;
        let e = self
            .entries
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or("That entry no longer exists.")?;
        e.context = context;
        e.start = start;
        e.end = end;
        e.note = note;
        Ok(())
    }

    pub fn delete_entry(&mut self, id: &str) -> Result<()> {
        let before = self.entries.len();
        self.entries.retain(|e| e.id != id);
        if self.entries.len() == before {
            return Err("That entry no longer exists.".into());
        }
        Ok(())
    }

    // ----- import --------------------------------------------------------

    /// Repairs anything an imported or hand-edited file could get wrong:
    /// dangling references, parent cycles, inverted entries.
    pub fn sanitize(&mut self) {
        self.version = SCHEMA_VERSION;
        let mut seen = HashSet::new();
        self.contexts.retain(|c| seen.insert(c.id.clone()));
        let ids: HashSet<String> = self.contexts.iter().map(|c| c.id.clone()).collect();

        for c in self.contexts.iter_mut() {
            if c.name.trim().is_empty() {
                c.name = "Untitled".into();
            }
            if c.parent.as_ref().is_some_and(|p| !ids.contains(p) || p == &c.id) {
                c.parent = None;
            }
        }
        // Break any parent cycles by lifting the offending context to the top.
        let parents: HashMap<String, Option<String>> =
            self.contexts.iter().map(|c| (c.id.clone(), c.parent.clone())).collect();
        let mut lift = Vec::new();
        for c in &self.contexts {
            let mut cur = c.parent.clone();
            let mut steps = 0;
            while let Some(p) = cur {
                if p == c.id || steps > parents.len() {
                    lift.push(c.id.clone());
                    break;
                }
                cur = parents.get(&p).cloned().flatten();
                steps += 1;
            }
        }
        for id in lift {
            if let Ok(c) = self.context_mut(&id) {
                c.parent = None;
            }
        }

        let fix = |c: &mut Option<String>| {
            if c.as_ref().is_some_and(|id| !ids.contains(id)) {
                *c = None;
            }
        };
        let mut seen = HashSet::new();
        self.entries.retain(|e| e.end > e.start && seen.insert(e.id.clone()));
        for e in self.entries.iter_mut() {
            fix(&mut e.context);
        }
        if let Some(r) = self.running.as_mut() {
            fix(&mut r.context);
        }
        if let Some(r) = self.rest.as_mut() {
            fix(&mut r.resume_context);
        }
        if let Some(r) = self.last_break.as_mut() {
            fix(&mut r.resume_context);
        }
        self.settings.break_percent = self.settings.break_percent.clamp(1, 100);
        if self.settings.week_start > 1 {
            self.settings.week_start = 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> (Data, String, String, String) {
        let mut d = Data::default();
        let motion = d.create_context("Motion", "#fff", None, 0).unwrap();
        let ae = d.create_context("After Effects", "#fff", Some(motion.clone()), 0).unwrap();
        let learning = d.create_context("Learning", "#fff", Some(ae.clone()), 0).unwrap();
        (d, motion, ae, learning)
    }

    #[test]
    fn timer_records_an_entry() {
        let mut d = Data::default();
        d.start(None, "x".into(), 1_000).unwrap();
        assert!(d.running.is_some());
        d.stop(61_000);
        assert!(d.running.is_none());
        assert_eq!(d.entries.len(), 1);
        assert_eq!(d.entries[0].end - d.entries[0].start, 60_000);
    }

    #[test]
    fn starting_again_switches_contexts() {
        let (mut d, motion, ae, _) = tree();
        d.start(Some(motion), String::new(), 0).unwrap();
        d.start(Some(ae.clone()), String::new(), 10_000).unwrap();
        assert_eq!(d.entries.len(), 1);
        assert_eq!(d.running.as_ref().unwrap().context, Some(ae));
    }

    #[test]
    fn cannot_move_into_own_branch() {
        let (mut d, motion, _, learning) = tree();
        assert!(d.move_context(&motion, Some(learning), None).is_err());
    }

    #[test]
    fn delete_keeping_time_moves_everything_up() {
        let (mut d, motion, ae, learning) = tree();
        d.add_entry(Some(ae.clone()), 0, 10, String::new()).unwrap();
        d.delete_context(&ae, true).unwrap();
        assert_eq!(d.entries[0].context, Some(motion.clone()));
        assert_eq!(d.context(&learning).unwrap().parent, Some(motion));
    }

    #[test]
    fn delete_branch_removes_its_time() {
        let (mut d, motion, ae, learning) = tree();
        d.add_entry(Some(learning), 0, 10, String::new()).unwrap();
        d.add_entry(Some(motion.clone()), 0, 10, String::new()).unwrap();
        d.delete_context(&ae, false).unwrap();
        assert_eq!(d.contexts.len(), 1);
        assert_eq!(d.entries.len(), 1);
        assert_eq!(d.entries[0].context, Some(motion));
    }

    #[test]
    fn break_stops_and_remembers_the_timer() {
        let (mut d, _, ae, _) = tree();
        d.start(Some(ae.clone()), String::new(), 0).unwrap();
        d.start_break(60_000, 3_600_000).unwrap();
        assert!(d.running.is_none());
        assert!(d.finish_rest(3_660_000));
        let lb = d.last_break.as_ref().unwrap();
        assert_eq!(lb.resume_context, Some(ae));
        assert!(lb.had_timer);
    }

    #[test]
    fn sanitize_repairs_cycles_and_dangling_refs() {
        let (mut d, motion, _, learning) = tree();
        d.context_mut(&motion).unwrap().parent = Some(learning);
        d.entries.push(Entry {
            id: "e".into(),
            context: Some("missing".into()),
            start: 0,
            end: 5,
            note: String::new(),
        });
        d.sanitize();
        assert!(d.contexts.iter().any(|c| c.parent.is_none()));
        assert_eq!(d.entries[0].context, None);
    }
}
