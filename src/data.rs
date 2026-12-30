use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Toggles {
    pub research: bool,
    pub plan: bool,
    pub questions: bool,
    pub explore: bool,
    pub subagents: bool,
    pub tdd: bool,
    pub docs: bool,
    pub security: bool,
    pub self_review: bool,
    pub report: bool,
    pub budget: bool,
    pub commit: bool,
    pub push: bool,
}

impl Default for Toggles {
    fn default() -> Self {
        Self::all_off()
    }
}

impl Toggles {
    pub const IDS: [&'static str; 13] = [
        "research",
        "plan",
        "questions",
        "explore",
        "subagents",
        "tdd",
        "docs",
        "security",
        "selfReview",
        "report",
        "budget",
        "commit",
        "push",
    ];

    pub fn all_off() -> Self {
        Self {
            research: false,
            plan: false,
            questions: false,
            explore: false,
            subagents: false,
            tdd: false,
            docs: false,
            security: false,
            self_review: false,
            report: false,
            budget: false,
            commit: false,
            push: false,
        }
    }

    pub fn get(&self, id: &str) -> bool {
        match id {
            "research" => self.research,
            "plan" => self.plan,
            "questions" => self.questions,
            "explore" => self.explore,
            "subagents" => self.subagents,
            "tdd" => self.tdd,
            "docs" => self.docs,
            "security" => self.security,
            "selfReview" => self.self_review,
            "report" => self.report,
            "budget" => self.budget,
            "commit" => self.commit,
            "push" => self.push,
            _ => false,
        }
    }

    pub fn set(&mut self, id: &str, value: bool) {
        match id {
            "research" => self.research = value,
            "plan" => self.plan = value,
            "questions" => self.questions = value,
            "explore" => self.explore = value,
            "subagents" => self.subagents = value,
            "tdd" => self.tdd = value,
            "docs" => self.docs = value,
            "security" => self.security = value,
            "selfReview" => self.self_review = value,
            "report" => self.report = value,
            "budget" => self.budget = value,
            "commit" => self.commit = value,
            "push" => self.push = value,
            _ => {}
        }
    }

    /// Push to main always includes a local commit.
    pub fn normalize(mut self) -> Self {
        if self.push {
            self.commit = true;
        }
        self
    }

    /// Apply one switch flip and keep dependent switches consistent.
    pub fn flip(&mut self, id: &str) {
        let value = !self.get(id);
        self.set(id, value);
        if id == "commit" && !value {
            self.push = false;
        }
        if id == "push" && value {
            self.commit = true;
        }
        if self.push {
            self.commit = true;
        }
    }

    pub fn on_count(&self) -> usize {
        Self::IDS.iter().filter(|id| self.get(id)).count()
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToggleDef {
    pub id: String,
    pub label: String,
    pub description: String,
    pub group: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ToggleGroup {
    pub id: String,
    pub title: String,
    pub blurb: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Preset {
    pub id: String,
    pub label: String,
    pub blurb: String,
    pub toggles: Toggles,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LockedControl {
    pub title: String,
    pub detail: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Habit {
    pub id: String,
    pub title: String,
    pub category: String,
    pub summary: String,
    pub when_to_use: String,
    pub directive: String,
    pub source_ids: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Template {
    pub id: String,
    pub title: String,
    pub category: String,
    pub blurb: String,
    pub raw: String,
    pub preset: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Source {
    pub id: String,
    pub title: String,
    pub org: String,
    pub year: String,
    pub url: String,
    pub category: String,
    pub summary: String,
    pub takeaway: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Sample {
    pub label: String,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Finding {
    pub title: String,
    pub body: String,
    pub refs: Vec<String>,
    #[serde(default)]
    pub wide: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Links {
    pub asiri_url: String,
    pub prompting_skill_url: String,
    pub research_url: String,
}

/// A directive added from the Mega Library.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CustomDirective {
    pub id: String,
    pub title: String,
    pub snippet: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TogglesFile {
    toggle_ids: Vec<String>,
    toggle_defs: Vec<ToggleDef>,
    toggle_groups: Vec<ToggleGroup>,
    presets: Vec<Preset>,
    default_toggles: Toggles,
    locked_controls: Vec<LockedControl>,
}

#[derive(Deserialize)]
struct HabitsFile {
    habits: Vec<Habit>,
    categories: Vec<String>,
}

#[derive(Deserialize)]
struct TemplatesFile {
    templates: Vec<Template>,
    categories: Vec<String>,
}

#[derive(Deserialize)]
struct SourcesFile {
    sources: Vec<Source>,
    categories: Vec<String>,
    checked: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SamplesFile {
    initial_prompt: String,
    samples: Vec<Sample>,
}

#[derive(Deserialize)]
struct SynthesisFile {
    findings: Vec<Finding>,
}

pub struct Data {
    pub toggle_ids: Vec<String>,
    pub toggle_defs: Vec<ToggleDef>,
    pub toggle_groups: Vec<ToggleGroup>,
    pub presets: Vec<Preset>,
    pub default_toggles: Toggles,
    pub locked_controls: Vec<LockedControl>,
    pub habits: Vec<Habit>,
    pub habit_categories: Vec<String>,
    pub templates: Vec<Template>,
    pub template_categories: Vec<String>,
    pub sources: Vec<Source>,
    pub source_categories: Vec<String>,
    pub source_checked: String,
    pub initial_prompt: String,
    pub samples: Vec<Sample>,
    pub findings: Vec<Finding>,
    pub links: Links,
}

impl Data {
    pub fn toggle_def(&self, id: &str) -> Option<&ToggleDef> {
        self.toggle_defs.iter().find(|def| def.id == id)
    }

    pub fn preset(&self, id: &str) -> Option<&Preset> {
        self.presets.iter().find(|preset| preset.id == id)
    }

    pub fn source(&self, id: &str) -> Option<&Source> {
        self.sources.iter().find(|source| source.id == id)
    }

    pub fn toggles_for_preset(&self, id: &str) -> Toggles {
        self.preset(id)
            .or_else(|| self.presets.first())
            .map(|preset| preset.toggles.clone().normalize())
            .unwrap_or_else(|| self.default_toggles.clone().normalize())
    }

    /// Returns the preset id that matches, or "custom".
    pub fn find_preset_id(&self, toggles: &Toggles) -> String {
        let normalized = toggles.clone().normalize();
        for preset in &self.presets {
            let preset_toggles = preset.toggles.clone().normalize();
            if ToggleIdsMatch(&preset_toggles, &normalized) {
                return preset.id.clone();
            }
        }
        "custom".to_string()
    }

    /// Unique sources for a habit, de-duplicated by short organization label.
    pub fn habit_sources<'a>(&'a self, habit: &Habit) -> Vec<&'a Source> {
        let mut seen: Vec<String> = Vec::new();
        let mut result = Vec::new();
        for id in &habit.source_ids {
            if let Some(source) = self.source(id) {
                let label = short_org(&source.org).to_string();
                if !seen.contains(&label) {
                    seen.push(label);
                    result.push(source);
                }
            }
        }
        result
    }

    /// Unique sources referenced by a finding, de-duplicated by short organization label.
    pub fn finding_sources<'a>(&'a self, finding: &Finding) -> Vec<&'a Source> {
        let mut seen: Vec<String> = Vec::new();
        let mut result = Vec::new();
        for id in &finding.refs {
            if let Some(source) = self.source(id) {
                let label = short_org(&source.org).to_string();
                if !seen.contains(&label) {
                    seen.push(label);
                    result.push(source);
                }
            }
        }
        result
    }
}

#[allow(non_snake_case)]
fn ToggleIdsMatch(a: &Toggles, b: &Toggles) -> bool {
    Toggles::IDS.iter().all(|id| a.get(id) == b.get(id))
}

pub fn short_org(org: &str) -> &str {
    if org.starts_with("OpenAI") {
        "OpenAI"
    } else if org.starts_with("Anthropic") {
        "Anthropic"
    } else if org.starts_with("Google") {
        "Google"
    } else if org.starts_with("Microsoft") {
        "Microsoft"
    } else if org.starts_with("GitHub") {
        "GitHub"
    } else if org.starts_with("OWASP") {
        "OWASP"
    } else if org == "Herbert Walde" {
        "H. Walde"
    } else {
        org
    }
}

fn parse<T: for<'de> Deserialize<'de>>(raw: &str, name: &str) -> T {
    serde_json::from_str(raw).unwrap_or_else(|err| panic!("invalid bundled data {name}: {err}"))
}

fn load() -> Data {
    let toggles: TogglesFile = parse(include_str!("../assets/data/toggles.json"), "toggles");
    let habits: HabitsFile = parse(include_str!("../assets/data/habits.json"), "habits");
    let templates: TemplatesFile = parse(include_str!("../assets/data/templates.json"), "templates");
    let sources: SourcesFile = parse(include_str!("../assets/data/sources.json"), "sources");
    let samples: SamplesFile = parse(include_str!("../assets/data/samples.json"), "samples");
    let synthesis: SynthesisFile = parse(include_str!("../assets/data/synthesis.json"), "synthesis");
    let links: Links = parse(include_str!("../assets/data/links.json"), "links");
    Data {
        toggle_ids: toggles.toggle_ids,
        toggle_defs: toggles.toggle_defs,
        toggle_groups: toggles.toggle_groups,
        presets: toggles.presets,
        default_toggles: toggles.default_toggles,
        locked_controls: toggles.locked_controls,
        habits: habits.habits,
        habit_categories: habits.categories,
        templates: templates.templates,
        template_categories: templates.categories,
        sources: sources.sources,
        source_categories: sources.categories,
        source_checked: sources.checked,
        initial_prompt: samples.initial_prompt,
        samples: samples.samples,
        findings: synthesis.findings,
        links,
    }
}

pub fn data() -> &'static Data {
    static DATA: OnceLock<Data> = OnceLock::new();
    DATA.get_or_init(load)
}
