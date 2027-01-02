//! Part Studio configuration edits (the Configurations panel), shared by the
//! panel and the agent API. The caller commits each as one microversion with
//! the description given here, then repairs visibility conditions
//! ([`commit_repair`]).

use noshape_model::configuration::{ConfigInput, ConfigValues, ConfigInputKind, ConfiguredParam, ListOption, SUPPRESSED_PARAM, VariableKind, fs_identifier};
use noshape_model::params::ParamValue;
use noshape_model::partstudio::PartStudio;
use noshape_model::reference::FeatureId;
use noshape_units::ExprValue;

/// After every configuration edit (Help "Repairing visibility conditions"):
/// conditions naming deleted inputs or options are removed. Returns the
/// inputs whose conditions changed (the panel shows "Visibility conditions
/// for … were updated").
pub fn commit_repair(ps: &mut PartStudio) -> Vec<String> {
    ps.configuration.repair_visibility()
}

pub const ADD_INPUT: &str = "Add configuration input";

/// "Configure Part Studio" › List / Checkbox (a Variable input goes
/// through [`add_variable_input`]). `label` is "List" or "Checkbox".
pub fn add_input(ps: &mut PartStudio, label: &str) -> String {
    let n = ps.configuration.inputs.len() + 1;
    let taken: Vec<String> = ps.configuration.inputs.iter().map(|i| i.id.clone()).collect();
    let kind = match label {
        "Checkbox" => ConfigInputKind::Checkbox { default: false },
        "Variable" => ConfigInputKind::Variable { kind: VariableKind::Length, default: ExprValue::new("10 mm"), min: None, max: None },
        _ => ConfigInputKind::List {
            // Live (part-studio/182): a new List has the one "Default" row.
            options: vec![ListOption { id: "Default".into(), name: "Default".into() }],
            default: "Default".into(),
        },
    };
    // Live (qa5 configurations (1)): the first List is "Configuration", the
    // next ones "List input 1", "List input 2"…
    let names: Vec<&str> = ps.configuration.inputs.iter().map(|i| i.name.as_str()).collect();
    let name = if label != "List" {
        format!("{label} {n}")
    } else if !names.contains(&"Configuration") {
        "Configuration".to_string()
    } else {
        (1..).map(|k| format!("List input {k}")).find(|c| !names.contains(&c.as_str())).unwrap_or_default()
    };
    // Live (CONFIG-INPUT-ID): a List gets a random internal id ("List_8iFesnytxapQpg", as the Variable Studio's);
    // the others FeatureScript ids from their names (Edit FeatureScript IDs… shows them).
    let id = if label == "List" || !matches!(label, "Checkbox" | "Variable") {
        std::iter::repeat_with(crate::vs_config::list_id).find(|i| !taken.contains(i)).unwrap_or_default()
    } else {
        fs_identifier(&name, &taken)
    };
    ps.configuration.inputs.push(ConfigInput { id: id.clone(), name, kind, visible_when: None, excluded: false });
    id
}

/// The "Variable input" and "Checkbox input" dialogs' new input, in a Part Studio or an assembly: its FeatureScript id
/// is made from its name ("My flag" → `My_flag`; live 10-27, 2458). Returns its id.
pub fn add_named_input(inputs: &mut Vec<ConfigInput>, name: &str, kind: ConfigInputKind) -> String {
    let taken: Vec<String> = inputs.iter().map(|i| i.id.clone()).collect();
    let id = fs_identifier(name, &taken);
    inputs.push(ConfigInput { id: id.clone(), name: name.to_string(), kind, visible_when: None, excluded: false });
    id
}

pub fn add_checkbox_input(ps: &mut PartStudio, name: &str, default: bool) -> String {
    add_named_input(&mut ps.configuration.inputs, name, ConfigInputKind::Checkbox { default })
}

pub const ADD_VARIABLE_INPUT: &str = "Add configuration variable";

/// The Create variable dialog with "Configuration variable" checked.
/// `kind`: LENGTH, ANGLE, INTEGER, REAL or TEXT.
pub fn add_variable_input(ps: &mut PartStudio, name: &str, kind: &str, value: &str, range: Option<(String, String)>) -> String {
    let vkind = match kind {
        "ANGLE" => VariableKind::Angle,
        "INTEGER" => VariableKind::Integer,
        "REAL" => VariableKind::Real,
        "TEXT" => VariableKind::Text,
        _ => VariableKind::Length,
    };
    let (min, max) = range.map(|(lo, hi)| (ExprValue::new(lo), ExprValue::new(hi))).unzip();
    add_named_input(&mut ps.configuration.inputs, name, ConfigInputKind::Variable { kind: vkind, default: ExprValue::new(value), min, max })
}

pub const RENAME_INPUT: &str = "Rename configuration input";

pub fn rename_input(ps: &mut PartStudio, input: &str, name: String) {
    if let Some(i) = ps.configuration.inputs.iter_mut().find(|i| i.id == input) {
        i.name = name;
    }
}

pub const DELETE_INPUT: &str = "Delete configuration input";

/// An input and every parameter it configures.
pub fn delete_input(ps: &mut PartStudio, input: &str) {
    ps.configuration.inputs.retain(|i| i.id != input);
    ps.configuration.configured.retain(|c| c.input != input);
}

pub const EDIT_VARIABLE_INPUT: &str = "Edit configuration variable";

/// A configuration variable's default value.
pub fn set_variable_default(ps: &mut PartStudio, input: &str, value: String) {
    if let Some(ConfigInput { kind: ConfigInputKind::Variable { default, .. }, .. }) = ps.configuration.inputs.iter_mut().find(|i| i.id == input) {
        *default = ExprValue::new(value);
    }
}

/// The configuration Variable dialog's edit: default and (for a kind
/// with units) range.
pub fn edit_variable_input(inputs: &mut [ConfigInput], input: &str, value: ExprValue, range: Option<(ExprValue, ExprValue)>) {
    if let Some(ConfigInput { kind: ConfigInputKind::Variable { default, min, max, .. }, .. }) = inputs.iter_mut().find(|i| i.id == input) {
        *default = value;
        if let Some((lo, hi)) = range {
            *min = Some(lo);
            *max = Some(hi);
        }
    }
}

pub const ADD_OPTION: &str = "Add configuration";

/// A List input's "Name" row: a new configuration. Returns its id.
pub fn add_option(ps: &mut PartStudio, input: &str, name: String) -> Option<String> {
    if let Some(ConfigInput { kind: ConfigInputKind::List { options, .. }, .. }) = ps.configuration.inputs.iter_mut().find(|i| i.id == input) {
        let taken: Vec<String> = options.iter().map(|o| o.id.clone()).collect();
        let id = noshape_model::configuration::fs_option_identifier(&name, &taken);
        options.push(ListOption { id: id.clone(), name });
        return Some(id);
    }
    None
}

pub const RENAME_OPTION: &str = "Rename configuration";

pub fn rename_option(ps: &mut PartStudio, input: &str, option: &str, name: String) {
    if let Some(ConfigInput { kind: ConfigInputKind::List { options, .. }, .. }) = ps.configuration.inputs.iter_mut().find(|i| i.id == input)
        && let Some(o) = options.iter_mut().find(|o| o.id == option)
    {
        o.name = name;
    }
}

pub const DELETE_OPTION: &str = "Delete configuration";

/// Delete a configuration of a List input (never its last one); the
/// default moves to the first configuration when it was the deleted one.
pub fn delete_option(ps: &mut PartStudio, input: &str, option: &str) {
    if let Some(ConfigInput { kind: ConfigInputKind::List { options, default }, .. }) = ps.configuration.inputs.iter_mut().find(|i| i.id == input)
        && options.len() > 1
    {
        options.retain(|o| o.id != option);
        if *default == option {
            *default = options[0].id.clone();
        }
    }
}

pub const SET_DEFAULT_OPTION: &str = "Set default configuration";

/// Make `option` its List input's default (live 1717's row menu "Set as default").
pub fn set_default_option(ps: &mut PartStudio, input: &str, option: &str) {
    if let Some(ConfigInput { kind: ConfigInputKind::List { options, default }, .. }) = ps.configuration.inputs.iter_mut().find(|i| i.id == input)
        && options.iter().any(|o| o.id == option)
    {
        *default = option.to_string();
    }
}

pub const DUPLICATE_OPTION: &str = "Duplicate configuration";

/// Duplicate a List input's configuration (live 1717 "Duplicate row"):
/// "Copy of <name>" right below it, with its configured values. Returns
/// the new configuration's id.
pub fn duplicate_option(ps: &mut PartStudio, input: &str, option: &str) -> Option<String> {
    let Some(ConfigInput { kind: ConfigInputKind::List { options, .. }, .. }) = ps.configuration.inputs.iter_mut().find(|i| i.id == input) else { return None };
    let at = options.iter().position(|o| o.id == option)?;
    let name = format!("Copy of {}", options[at].name);
    let taken: Vec<String> = options.iter().map(|o| o.id.clone()).collect();
    let id = noshape_model::configuration::fs_option_identifier(&name, &taken);
    options.insert(at + 1, ListOption { id: id.clone(), name });
    for c in ps.configuration.configured.iter_mut().filter(|c| c.input == input) {
        if let Some(v) = c.values.get(option).cloned() {
            c.values.insert(id.clone(), v);
        }
    }
    Some(id)
}

pub const MOVE_OPTION: &str = "Move configuration";

/// Move a List input's configuration `by` rows (-1 up, 1 down; live 1712's
/// row menu "Move down").
pub fn move_option(ps: &mut PartStudio, input: &str, option: &str, by: isize) {
    if let Some(ConfigInput { kind: ConfigInputKind::List { options, .. }, .. }) = ps.configuration.inputs.iter_mut().find(|i| i.id == input)
        && let Some(at) = options.iter().position(|o| o.id == option)
    {
        let to = at as isize + by;
        if to >= 0 && (to as usize) < options.len() {
            options.swap(at, to as usize);
        }
    }
}

pub const UNCONFIGURE_PARAMETER: &str = "Unconfigure parameter";

/// A configured parameter's Unconfigure (the feature dialog's configure
/// mode, clicking a configured field again): its column goes; the feature
/// keeps its own value. False when it wasn't configured.
pub fn unconfigure_parameter(ps: &mut PartStudio, feature: FeatureId, param: &str) -> bool {
    let n = ps.configuration.configured.len();
    ps.configuration.configured.retain(|c| !(c.feature == feature && c.param == param));
    ps.configuration.configured.len() < n
}

pub const CONFIGURE_PARAMETER: &str = "Configure parameter";

/// Configure a feature parameter (or its suppression, [`SUPPRESSED_PARAM`])
/// by a List or Checkbox input: every configuration starts with the current
/// value. Returns false when the parameter or input doesn't allow it.
pub fn configure_parameter(ps: &mut PartStudio, feature: FeatureId, param: &str, input: &str) -> bool {
    let Some(f) = ps.feature(feature) else { return false };
    let current = if param == SUPPRESSED_PARAM { Some(ParamValue::Bool(f.suppressed)) } else { f.params.get(param).cloned() };
    let Some(current) = current else { return false };
    let keys: Vec<String> = match ps.configuration.inputs.iter().find(|i| i.id == input).map(|i| &i.kind) {
        Some(ConfigInputKind::List { options, .. }) => options.iter().map(|o| o.id.clone()).collect(),
        Some(ConfigInputKind::Checkbox { .. }) => vec!["true".into(), "false".into()],
        _ => return false,
    };
    let values = keys.into_iter().map(|k| (k, current.clone())).collect();
    ps.configuration.configured.push(ConfiguredParam { input: input.to_string(), feature, param: param.to_string(), values });
    true
}

pub const EDIT_CONFIGURED_VALUE: &str = "Edit configured value";

/// A configured parameter's value in one configuration (`key`: the option
/// id, or "true"/"false"), typed as text: enums and texts keep their kind,
/// anything else is an expression.
pub fn set_configured_text(ps: &mut PartStudio, index: usize, key: &str, text: String) {
    if let Some(cp) = ps.configuration.configured.get_mut(index) {
        let new = match cp.values.get(key) {
            Some(ParamValue::Enum(_)) => ParamValue::Enum(text.trim().to_string()),
            Some(ParamValue::Text(_)) => ParamValue::Text(text),
            _ => ParamValue::Expr(ExprValue::new(text)),
        };
        cp.values.insert(key.to_string(), new);
    }
}

/// A configured parameter's value in one configuration, as a value.
pub fn set_configured_value(ps: &mut PartStudio, index: usize, key: &str, value: ParamValue) {
    if let Some(cp) = ps.configuration.configured.get_mut(index) {
        cp.values.insert(key.to_string(), value);
    }
}

pub const REORDER_INPUTS: &str = "Reorder configuration inputs";

/// Drag input `from` onto input `to`'s place.
pub fn reorder_inputs(ps: &mut PartStudio, from: &str, to: &str) {
    let inputs = &mut ps.configuration.inputs;
    if let (Some(from), Some(to)) = (inputs.iter().position(|i| i.id == from), inputs.iter().position(|i| i.id == to))
        && from != to
    {
        let input = inputs.remove(from);
        inputs.insert(to, input);
    }
}

/// The unit dimension of a configuration variable kind (`None`: text).
pub fn kind_dim(kind: VariableKind) -> Option<noshape_units::Dim> {
    use noshape_units::Dim;
    match kind {
        VariableKind::Length => Some(Dim::LENGTH),
        VariableKind::Angle => Some(Dim::ANGLE),
        VariableKind::Integer | VariableKind::Real => Some(Dim::UNITLESS),
        VariableKind::Text => None,
    }
}

/// The dimension an input's value is typed in; `None`: a text, a list, a checkbox.
pub fn input_dim(input: &ConfigInput) -> Option<noshape_units::Dim> {
    let ConfigInputKind::Variable { kind, .. } = &input.kind else { return None };
    kind_dim(*kind)
}

/// A configuration variable value outside its range: the message the
/// Configurations box shows under the field (the value isn't applied).
pub fn value_error(input: &ConfigInput, text: &str, units: &noshape_units::UnitPrefs) -> Option<String> {
    let ConfigInputKind::Variable { kind, min, max, .. } = &input.kind else { return None };
    let dim = kind_dim(*kind)?;
    let eval = |t: &str| noshape_units::evaluate_as(t, dim, units, &noshape_units::EmptyScope).ok().map(|q| q.value / units.si_factor(dim));
    let v = eval(text)?;
    let lo = min.as_ref().and_then(|m| eval(&m.text));
    let hi = max.as_ref().and_then(|m| eval(&m.text));
    let bound = |b: Option<f64>| b.map(noshape_units::bound_digits).unwrap_or_default();
    let out = lo.is_some_and(|l| v < l) || hi.is_some_and(|h| v > h);
    out.then(|| format!("Enter a value between {} and {}. Current value is {}.", bound(lo), bound(hi), noshape_units::format_number(v, 6)))
}

/// A value typed in the Configurations box: a bare number takes the workspace unit, "25" → "25 mm" (lengths) /
/// "25 deg" (angles) (live qa5 C8), and so does a sum of them, "20+5" → "(20+5) mm" (live asm-cfgvarbox3).
pub fn typed_value(input: &ConfigInput, text: &str, units: &noshape_units::UnitPrefs) -> String {
    match input_dim(input) {
        Some(dim) => noshape_model::quantity_text::commit_text(text, dim, units, &noshape_units::EmptyScope),
        None => text.to_string(),
    }
}

/// A configuration variable's default and range as its dialog keeps them: bare numbers with the document's unit.
pub fn complete_units(inputs: &mut [ConfigInput], input: &str, units: &noshape_units::UnitPrefs) {
    let Some(ConfigInputKind::Variable { kind, default, min, max }) = inputs.iter_mut().find(|i| i.id == input).map(|i| &mut i.kind) else { return };
    let Some(dim) = kind_dim(*kind) else { return };
    for e in std::iter::once(default).chain(min).chain(max) {
        *e = ExprValue::new(noshape_model::quantity_text::commit_text(&e.text, dim, units, &noshape_units::EmptyScope));
    }
}

/// The tooltip of the Configurations box's field: "Height: (Default: 40 mm)", or what is wrong with a value out of range.
pub fn value_tip(input: &ConfigInput, text: &str, units: &noshape_units::UnitPrefs) -> String {
    value_error(input, text, units).unwrap_or_else(|| format!("{}: (Default: {})", input.name, typed_value(input, &input.default_text(), units)))
}

/// The chosen values that the inputs as they are now still take. Each other one (its input or option gone, of another
/// kind, out of its range) is left out, so that input alone shows its default.
pub fn fitting(inputs: &[ConfigInput], chosen: &ConfigValues, units: &noshape_units::UnitPrefs) -> ConfigValues {
    let fits = |id: &String, v: &String| inputs.iter().find(|i| i.id == *id).is_some_and(|i| takes(i, v, units));
    ConfigValues(chosen.0.iter().filter(|(id, v)| fits(id, v)).map(|(id, v)| (id.clone(), v.clone())).collect())
}

fn takes(input: &ConfigInput, value: &str, units: &noshape_units::UnitPrefs) -> bool {
    match &input.kind {
        ConfigInputKind::List { options, .. } => options.iter().any(|o| o.id == value),
        ConfigInputKind::Checkbox { .. } => value == "true" || value == "false",
        ConfigInputKind::Variable { .. } => input_dim(input).is_none_or(|dim| {
            noshape_units::evaluate_as(value, dim, units, &noshape_units::EmptyScope).is_ok() && value_error(input, value, units).is_none()
        }),
        ConfigInputKind::Text { .. } => true,
    }
}

/// The values a Part Studio is evaluated in: its defaults overridden by the given ones (an input it doesn't have is
/// left out).
pub fn current(ps: &PartStudio, chosen: &ConfigValues) -> ConfigValues {
    let mut v = ps.configuration.defaults();
    for (k, val) in &chosen.0 {
        if v.0.contains_key(k) {
            v.0.insert(k.clone(), val.clone());
        }
    }
    v
}

/// [`current`] with the values chosen in the tab's Configurations box: the ones that fit ([`fitting`]).
pub fn active(ps: &PartStudio, chosen: &ConfigValues, units: &noshape_units::UnitPrefs) -> ConfigValues {
    current(ps, &fitting(&ps.configuration.inputs, chosen, units))
}

// ------------------------------------------------------------ inputs between studios

pub const PASTE_INPUTS: &str = "Paste configuration inputs";
/// Paste inputs when every copied input's internal ID is taken (live ui-parity config-panel-paste-inputs).
pub const NOTHING_PASTED: &str = "No inputs pasted. Existing inputs have the same internal FeatureScript ID.";

/// Paste inputs: the copied inputs whose ids this studio doesn't have yet;
/// visibility conditions needing missing inputs are repaired. Returns the
/// pasted inputs' names and whether conditions were repaired.
pub fn paste_inputs(ps: &mut PartStudio, copied: Vec<ConfigInput>) -> (Vec<String>, bool) {
    let mut pasted = Vec::new();
    for i in copied {
        if !ps.configuration.inputs.iter().any(|x| x.id == i.id) {
            pasted.push(i.name.clone());
            ps.configuration.inputs.push(i);
        }
    }
    let repaired = !ps.configuration.repair_visibility().is_empty();
    (pasted, repaired)
}

pub const INPUT_PROPAGATION: &str = "Input propagation";

/// Input propagation: the Derived features of `ps` whose source Part Studio
/// (in `doc`) has a List / Checkbox input with `input`'s id and kind, with
/// whether each is propagated already.
pub fn propagation_candidates(doc: &noshape_model::Document, ps: &PartStudio, input: &str) -> Vec<(FeatureId, String, bool)> {
    use noshape_model::regen::features::importing::DERIVED_CONFIG_PREFIX;
    let Some(own) = ps.configuration.inputs.iter().find(|i| i.id == input) else { return Vec::new() };
    if !matches!(own.kind, ConfigInputKind::List { .. } | ConfigInputKind::Checkbox { .. }) {
        return Vec::new();
    }
    let source_input = |tab: &str| -> Option<ConfigInput> {
        doc.tabs.iter().find(|t| t.id.to_string() == tab).and_then(|t| match &t.content {
            noshape_model::document::TabContent::PartStudio(s) => s.configuration.inputs.iter().find(|i| i.id == input).cloned(),
            _ => None,
        })
    };
    let param = format!("{DERIVED_CONFIG_PREFIX}{input}");
    ps.features
        .iter()
        .filter(|f| f.type_id == "importDerived")
        .filter(|f| source_input(f.params.text("partStudio")).is_some_and(|s| std::mem::discriminant(&s.kind) == std::mem::discriminant(&own.kind)))
        .map(|f| (f.id, f.name.clone(), ps.configuration.configured.iter().any(|c| c.feature == f.id && c.param == param)))
        .collect()
}

/// Propagate inputs to Derived features: each (input, feature) gets a
/// configured column mapping every option to the same option of the source.
pub fn propagate_inputs(ps: &mut PartStudio, picks: &[(String, FeatureId)]) {
    use noshape_model::regen::features::importing::DERIVED_CONFIG_PREFIX;
    for (input, f) in picks {
        let Some(i) = ps.configuration.inputs.iter().find(|i| &i.id == input) else { continue };
        let keys: Vec<String> = match &i.kind {
            ConfigInputKind::List { options, .. } => options.iter().map(|o| o.id.clone()).collect(),
            ConfigInputKind::Checkbox { .. } => vec!["true".into(), "false".into()],
            _ => continue,
        };
        let param = format!("{DERIVED_CONFIG_PREFIX}{input}");
        if ps.configuration.configured.iter().any(|c| c.feature == *f && c.param == param) {
            continue;
        }
        let values = keys.iter().map(|k| (k.clone(), ParamValue::Text(k.clone()))).collect();
        ps.configuration.configured.push(ConfiguredParam { input: input.clone(), feature: *f, param, values });
    }
}

pub const EDIT_IDS: &str = "Edit FeatureScript IDs";
pub const EDIT_VISIBILITY: &str = "Edit visibility conditions";

/// Visibility conditions… of one input (None: always shown).
pub fn set_visibility(ps: &mut PartStudio, input: &str, v: Option<noshape_model::configuration::Visibility>) {
    if let Some(i) = ps.configuration.inputs.iter_mut().find(|i| i.id == input) {
        i.visible_when = v;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// User 2027-01-02: an edit of the inputs resets the values it no longer fits one by one, never all together.
    #[test]
    fn each_chosen_value_that_no_longer_fits_is_left_out_alone() {
        let units = noshape_units::UnitPrefs::default();
        let mut ps = PartStudio::new();
        let size = add_input(&mut ps, "List");
        let large = add_option(&mut ps, &size, "Large".into()).unwrap();
        let pin = add_checkbox_input(&mut ps, "Pin", false);
        let range = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        let length = add_variable_input(&mut ps, "w", "LENGTH", "10 mm", range("5 mm", "100 mm"));
        let count = add_variable_input(&mut ps, "n", "INTEGER", "2", range("1", "9"));
        let values = |pairs: &[(&str, &str)]| ConfigValues(pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect());
        let all = values(&[(&size, &large), (&pin, "true"), (&length, "20 mm"), (&count, "3")]);
        assert_eq!(fitting(&ps.configuration.inputs, &all, &units), all);
        for (input, wrong) in [(&size, "gone"), (&pin, "maybe"), (&length, "200 mm"), (&length, "20 deg"), (&count, "0")] {
            let mut given = all.clone();
            given.0.insert(input.clone(), wrong.into());
            let mut rest = all.clone();
            rest.0.remove(input);
            assert_eq!(fitting(&ps.configuration.inputs, &given, &units), rest, "{input} = {wrong}");
            assert_eq!(active(&ps, &given, &units).0[input], ps.configuration.defaults().0[input], "its default instead");
        }
        let mut given = all.clone();
        given.0.insert("another".into(), "1".into());
        assert_eq!(fitting(&ps.configuration.inputs, &given, &units), all, "an input that isn't there");
    }

    /// CONFIG-INPUT-ID: a new List's internal id is live's random "List_" + 14 letters and digits (the Variable
    /// Studio's form), unique, not its name; a Checkbox keeps a FeatureScript id from its name.
    #[test]
    fn a_new_list_gets_a_random_internal_id() {
        let mut ps = PartStudio::new();
        let (a, b) = (add_input(&mut ps, "List"), add_input(&mut ps, "List"));
        for id in [&a, &b] {
            assert!(id.starts_with("List_") && id.len() == 19 && id[5..].chars().all(|c| c.is_ascii_alphanumeric()), "{id}");
        }
        assert_ne!(a, b);
        let c = add_input(&mut ps, "Checkbox");
        assert!(!c.starts_with("List_"), "{c}");
    }

    /// qa5 C1: the first List is "Configuration" (also after a variable
    /// input), then "List input 1", "List input 2".
    #[test]
    fn a_new_list_is_named_configuration() {
        let mut ps = PartStudio::new();
        add_variable_input(&mut ps, "d", "LENGTH", "10 mm", None);
        let id = add_input(&mut ps, "List");
        assert_eq!(ps.configuration.inputs.iter().find(|i| i.id == id).unwrap().name, "Configuration");
        let id2 = add_input(&mut ps, "List");
        assert_eq!(ps.configuration.inputs.iter().find(|i| i.id == id2).unwrap().name, "List input 1");
        let id3 = add_input(&mut ps, "List");
        assert_eq!(ps.configuration.inputs.iter().find(|i| i.id == id3).unwrap().name, "List input 2");
    }

    /// Live asm-cfgvarbox3 (12-30): what the Configurations box makes of a typed length, and says under the pointer.
    #[test]
    fn a_typed_length_takes_its_unit() {
        let mut ps = PartStudio::new();
        let id = add_variable_input(&mut ps, "Height", "LENGTH", "40 mm", Some(("10 mm".into(), "100 mm".into())));
        let input = ps.configuration.inputs.iter().find(|i| i.id == id).unwrap();
        let units = noshape_units::UnitPrefs::default();
        for (typed, kept) in [("55", "55 mm"), ("2 in", "2 in"), ("20+5", "(20+5) mm"), ("abc", "abc")] {
            assert_eq!(typed_value(input, typed, &units), kept, "{typed}");
        }
        assert_eq!(value_tip(input, "55 mm", &units), "Height: (Default: 40 mm)");
        assert_eq!(value_tip(input, "500 mm", &units), "Enter a value between 10.0 and 100. Current value is 500.");
    }
}
