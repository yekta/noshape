//! The tokens. A field's key in a theme file is its path, with dashes: `Theme::view3d.plane.outline` is `outline` under
//! `[view3d.plane]`. To add one, add the field here and its value to the theme files that extend nothing.

use crate::listed::{Kind, Listed};
use crate::parse::{HexMap, Reader, ShadowLayer, Token, join};
use crate::Color;

macro_rules! tokens {
    ($(#[doc = $about:literal])* $name:ident { $($(#[doc = $doc:literal])* $field:ident: $ty:ty),* $(,)? }) => {
        $(#[doc = $about])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name {
            $($(#[doc = $doc])* pub $field: $ty),*
        }

        impl Token for $name {
            fn read(r: &mut Reader, key: &str) -> Option<Self> {
                $(let $field = <$ty as Token>::read(r, &join(key, stringify!($field)));)*
                Some(Self { $($field: $field?),* })
            }

            fn list(key: &str, says: &str, out: &mut Vec<Listed>) {
                out.push(Listed::group(key, says, concat!($($about),*)));
                $(<$ty as Token>::list(&join(key, stringify!($field)), concat!($($doc),*), out);)*
            }
        }
    };
}

macro_rules! choices {
    ($(#[doc = $about:literal])* $name:ident { $($variant:ident = $text:literal),* $(,)? }) => {
        $(#[doc = $about])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name {
            $($variant),*
        }

        impl Token for $name {
            fn read(r: &mut Reader, key: &str) -> Option<Self> {
                r.choice(key, &[$(($text, $name::$variant)),*])
            }

            fn list(key: &str, says: &str, out: &mut Vec<Listed>) {
                out.push(Listed::token(key, says, concat!($($about),*), Kind::Choice(&[$($text),*])));
            }
        }
    };
}

tokens! {
    Theme {
        /// Shown where themes are chosen.
        name: String,
        /// Whether it is a light or a dark theme: what stays light in a dark one, and which drawn art fits.
        mode: Mode,
        surface: Surface,
        state: State,
        text: Text,
        icon: Icon,
        border: Border,
        /// The main button, and whatever is switched on.
        action: Action,
        accent: Tone,
        success: Tone,
        warning: Tone,
        danger: Tone,
        info: Tone,
        opacity: Opacity,
        font: Font,
        space: Space,
        radius: Radius,
        size: Size,
        width: Width,
        window: WindowSize,
        picture: Picture,
        glyph: GlyphSize,
        shadow: Shadow,
        motion: Motion,
        panel: PanelLook,
        boolean: BooleanLook,
        field: FieldLook,
        segment: SegmentLook,
        shell: ShellLook,
        search: SearchLook,
        list: ListLook,
        form: FormLook,
        button: ButtonLook,
        tool: ToolLook,
        row: RowLook,
        rollback: RollbackLook,
        notice: NoticeLook,
        dimension: DimensionLook,
        modal: ModalLook,
        measure: MeasureLook,
        appearance: AppearanceLook,
        section: SectionLook,
        drawing_dialog: DrawingDialog,
        keys: KeysLook,
        menu: MenuLook,
        select: SelectLook,
        start: StartLook,
        empty: EmptyLook,
        version_graph: VersionGraph,
        progress: ProgressLook,
        tooltip: TooltipLook,
        view3d: View3d,
        bridge: Bridge<Color>,
        /// Typed-in colours of screens not migrated yet, by their Classic light value.
        bridge_hex: HexMap,
    }
}

choices! { Mode { Light = "light", Dark = "dark" } }
choices! {
    /// Panels against the window's edges, or floating over the canvas.
    PanelStyle { Docked = "docked", Floating = "floating" }
}
choices! {
    /// A lit line or point: its own colour showing through the middle, or covered, with a smooth edge.
    Mark { SeeThrough = "see-through", Solid = "solid" }
}
choices! { BooleanStyle { Checkbox = "checkbox", Switch = "switch" } }
choices! {
    /// A field's label beside it, or above it.
    FieldLabel { Inline = "inline", Stacked = "stacked" }
}
choices! {
    /// A running tool's button looks pushed in, or is only filled.
    ToolPressed { Sunken = "sunken", Flat = "flat" }
}
choices! {
    /// A shortcut's keys: outlined and touching, or filled and apart.
    KeyStyle { Outlined = "outlined", Filled = "filled" }
}

tokens! { PanelLook { style: PanelStyle } }
tokens! {
    BooleanLook {
        /// What a yes or no setting is drawn as.
        style: BooleanStyle,
        /// Of a checkbox and its label.
        radius: f32,
        text: f32,
        ink: Color,
        ink_hover: Color,
        /// A checkbox's outline while it is off.
        line: Color,
        ring: Color,
    }
}
choices! {
    /// A field is a line under its value, or a filled box.
    FieldStyle { Underlined = "underlined", Filled = "filled" }
}
choices! {
    /// A row of tabs in a dialog: a line under the one shown, or segments on a track.
    TabStyle { Underlined = "underlined", Segmented = "segmented" }
}
choices! {
    /// What ✓ and ✕ are drawn with: their own coloured icons, or plain marks in the button's text colour.
    MarkStyle { Icons = "icons", Plain = "plain" }
}

tokens! { FieldLook {
        style: FieldStyle,
        label: FieldLabel,
        /// A field of picks taking the next one.
        picking: Color,
    } }

tokens! {
    /// The track and the raised part of segmented tabs.
    SegmentLook { track: Color, thumb: Color }
}

tokens! {
    /// The document window around the 3D view.
    ShellLook {
        /// The room each part takes, a floating one's margins included.
        navbar: f32,
        /// The toolbar's height.
        toolbar: f32,
        /// The left strip's width.
        rail: f32,
        /// The width of the feature list.
        list: f32,
        /// The height of the row of tabs.
        tabs: f32,
        /// From a window's edge to what floats in it, in every window.
        side: f32,
        /// Between floating parts.
        gap: f32,
        navbar_fill: Color,
        rail_fill: Color,
        rail_on: Color,
        rail_ink: Color,
        /// A button's size in the strips.
        rail_button: f32,
        /// The right strip's buttons beside the one whose panel is open, and their outline.
        strip_other: Color,
        strip_line: Color,
        /// The app's name and the document's in the bar at the top.
        brand: f32,
        brand_ink: Color,
        brand_mark: f32,
        brand_gap: f32,
        /// The text size of the document's name.
        name: f32,
        name_weight: f32,
        /// Where a notice stands, from the window's top.
        notice: f32,
        /// The button that hides or shows the list.
        list_toggle_line: Color,
        list_toggle_hover: Color,
        /// How far up a list that goes on below fades into its panel.
        more_height: f32,
        tab: ShellTab,
        tabs_fill: Color,
    }
}

tokens! {
    /// The document's tabs under the 3D view.
    ShellTab { height: f32, top: f32, radius: f32, gap: f32, fill: Color, on: Color, text: Color, on_text: Color, on_line: Color, shadow: Vec<ShadowLayer>, on_shadow: Vec<ShadowLayer> }
}

tokens! {
    /// The search box over a list and the room around it.
    SearchLook {
        height: f32, top: f32, bottom: f32, left: f32, right: f32, gap: f32,
        /// The room between the box and a button beside it.
        beside: f32,
        /// The box's own width beside a button; 0: all there is.
        beside_width: f32,
        /// The outline of a pressed button beside it, and its top edge.
        toggle_line: Color,
        toggle_edge: Color,
    }
}

tokens! {
    /// The list a dropdown opens; `on` is the row the keyboard or pointer is at, `side` the room beside the rows.
    ListLook { row: f32, side: f32, top: f32, bottom: f32, inset: f32, row_radius: f32, radius: f32, fill: Color, shadow: Vec<ShadowLayer>, text: Color, on: Color, on_text: Color }
}

tokens! {
    /// The feature dialogs.
    FormLook {
        /// Where it opens in the graphics area.
        left: f32,
        top: f32,
        width: f32,
        max_height: f32,
        fill: Color,
        /// The outline of a value or a group that is wrong.
        error: Color,
        radius: f32,
        shadow: Vec<ShadowLayer>,
        tabs: TabStyle,
        /// Room at the sides of the settings, between them, and under the last.
        pad: f32,
        gap: f32,
        bottom: f32,
        /// How far a row reaches into `pad`.
        bleed: f32,
        /// Room above a selection field, and under the last one before another setting.
        selection_gap: f32,
        /// Kept free at the right of a setting that has no button there.
        aside: f32,
        /// Right of a checkbox or switch.
        toggle_end: f32,
        /// The names of a table's levels.
        level: Color,
        header: FormHeader,
        action: FormAction,
        /// The small buttons beside a field: flip, mate connector, create selection.
        side: FormSide,
        foot: FormFoot,
    }
}

tokens! {
    FormHeader { height: f32, left: f32, right: f32, gap: f32, fill: Color, line: Color, size: f32, weight: f32 }
}

tokens! {
    /// ✓ and ✕.
    FormAction {
        marks: MarkStyle,
        size: f32,
        radius: f32,
        /// ✓ at rest.
        accept: Color,
        accept_hover: Color,
        accept_pressed: Color,
        accept_mark: Color,
        accept_off: Color,
        /// Of the whole button while OK can't be pressed.
        off_opacity: f32,
        /// ✕ at rest.
        cancel: Color,
        cancel_hover: Color,
        cancel_pressed: Color,
        cancel_mark: Color,
    }
}

tokens! {
    /// `line` is drawn under a hovered one.
    FormSide { size: f32, radius: f32, on: Color, hover: Color, line: Color }
}

tokens! {
    /// The preview slider and the help button.
    FormFoot {
        height: f32,
        left: f32,
        right: f32,
        gap: f32,
        track: Color,
        track_off: Color,
        knob: Color,
        knob_off: Color,
        rim: Color,
        track_on: Color,
        track_height: f32,
        track_radius: f32,
        knob_size: f32,
        knob_shadow: Vec<ShadowLayer>,
        /// While the slider is still.
        knob_shadow_off: Vec<ShadowLayer>,
        /// The help button's sign.
        help: Color,
        button: FootButton,
    }
}

tokens! {
    /// The small button beside a dialog's slider.
    FootButton {
        width: f32,
        height: f32,
        radius: f32,
        fill: Color,
        on: Color,
        line: Color,
        text: Color,
        weight: f32,
    }
}

tokens! {
    /// A dialog in the middle of the window.
    ModalLook {
        radius: f32,
        line: Color,
        /// The outline of one that draws its own title row (a release candidate).
        form_line: Color,
        /// Under its header and over its buttons.
        rule: Color,
        /// The title row's height.
        header: f32,
        left: f32,
        right: f32,
        /// The title's text size.
        title: f32,
        weight: f32,
        ink: Color,
        /// The title on the Documents page.
        page_weight: f32,
        page_ink: Color,
        /// The size of its ✕ button.
        close: f32,
        close_radius: f32,
        close_mark: Color,
        close_mark_hover: Color,
        close_hover: Color,
        /// Beside, over and under the body.
        pad: f32,
        top: f32,
        bottom: f32,
        gap: f32,
        text: f32,
        name_weight: f32,
        foot_gap: f32,
        foot_x: f32,
        foot_y: f32,
        note_radius: f32,
        /// The box that lists what is picked.
        picks_radius: f32,
        picks_fill: Color,
        picks_line: Color,
        picks_active: Color,
        picks_text: Color,
        /// A checkbox with no name beside it.
        check_radius: f32,
        check_fill: Color,
        check_line: Color,
        check_on: Color,
    }
}

tokens! {
    /// The Measure panel and Mass and section properties.
    MeasureLook {
        /// The Measure panel, and its place from the graphics area's bottom right corner.
        width: f32,
        right: f32,
        bottom: f32,
        /// Room at the sides of every row; with 0 each kind of row has its own.
        side: f32,
        /// A row's height, and a value's, a pick's or a list's in it; with 0 each kind of row has its own.
        row: f32,
        /// The height of a value, a pick or a list in a row; 0: each kind has its own.
        cell: f32,
        /// The text size of a value's name.
        name: f32,
        name_ink: Color,
        /// A result with its unit in one text.
        text: f32,
        line: Color,
        /// Under a result while it is typed over.
        edit: Color,
        number_face: NumberFace,
        /// The text size of a number.
        number: f32,
        number_weight: f32,
        number_line: Color,
        /// A number clicked to be copied, and its row.
        picked: Color,
        picked_ink: Color,
        picked_row: Color,
        /// The width of X, Y and Z before their values.
        axis: f32,
        axis_ink: Color,
        /// The X value's letter.
        x: Color,
        /// The Y value's letter.
        y: Color,
        /// The Z value's letter.
        z: Color,
        /// The background of the row at the foot.
        foot: Color,
        picks: MeasurePicks,
        select: MeasureSelect,
    }
}
choices! {
    /// A measured number stands out by its typeface, or reads as the text around it.
    NumberFace { Mono = "mono", Ui = "ui" }
}
tokens! {
    /// The field of what is measured: its name, then a row for each pick.
    MeasurePicks {
        radius: f32,
        line: Color,
        active: Color,
        rest: Color,
        fill: Color,
        ink: Color,
        /// The text size of its name while nothing is picked.
        name_empty: f32,
        /// The text size of its name above the picks.
        name: f32,
        text: f32,
        /// Every other pick's background.
        stripe: Color,
    }
}
tokens! {
    /// The appearance editor: colours to choose from, a slider, small fields.
    AppearanceLook {
        /// What the colours lie on.
        ground: Color,
        /// Around a colour, and under one that is see-through.
        frame: Color,
        swatch_radius: f32,
        /// Around the colour in use.
        taken: Color,
        tab_line: Color,
        /// The names of its fields.
        label: Color,
        ink: Color,
        text: f32,
        line: Color,
        /// The line of a field being typed in.
        edit: Color,
        track: Color,
        knob: Color,
        knob_line: Color,
        /// The + that keeps a colour.
        add: Color,
        /// The ring where the mixer's colour is.
        pick: Color,
        /// The ✕ that takes a kept colour away.
        cross: Color,
    }
}
tokens! {
    /// The Section view dialog, and the box that asks for a plane beside it.
    SectionLook {
        side: f32,
        tab_line: Color,
        radius: f32,
        line: Color,
        active: Color,
        fill: Color,
        fill_active: Color,
        /// How far the list stands out to the left of its row.
        select_out: f32,
        select_width: f32,
        plane: SectionPlane,
    }
}
tokens! {
    SectionPlane {
        fill: Color,
        /// Its outline.
        frame: Color,
        radius: f32,
        /// The mark of the plane it asks for.
        dot: Color,
        line: Color,
        ink: Color,
        /// Its ✓.
        accept: Color,
    }
}
tokens! {
    /// The drawing's floating dialogs.
    DrawingDialog {
        shadow: Vec<ShadowLayer>,
        line: Color,
        /// Its ✓.
        accept: Color,
        /// Its button that applies and stays open.
        apply: Color,
        accept_off: Color,
        text: f32,
        picks: DrawingPicks,
    }
}
tokens! {
    /// The field of what is picked, in a drawing's dialog. `rule` stands under the setting after it.
    DrawingPicks {
        radius: f32,
        line: Color,
        fill: Color,
        /// The text size of its name.
        name: f32,
        /// The line under the setting after it.
        rule: Color,
    }
}
tokens! { MeasureSelect { radius: f32, fill: Color, line: Color, text: f32, ink: Color, arrow: Color } }

tokens! {
    /// The box a sketch dimension is typed into.
    DimensionLook {
        width: f32,
        /// From the dimension's value to the box's left edge.
        left: f32,
        /// The field alone, as a new shape shows it.
        bare_width: f32,
        bare_height: f32,
        bare_left: f32,
        /// The width of the part one drags it by.
        grip: f32,
        height: f32,
        field_height: f32,
        /// The box of a shape being drawn.
        drawing_height: f32,
        /// The box beside a handle of the 3D view.
        handle_height: f32,
        gap: f32,
        radius: f32,
        fill: Color,
        line: Color,
        shadow: Vec<ShadowLayer>,
        /// The field's edge with the keyboard and without.
        focus: Color,
        rest: Color,
        /// Around the field of a shape being drawn.
        drawing: Color,
        /// Round a dimension that has configurations.
        configured: Color,
        /// The button for tolerance and precision.
        tool: f32,
        tool_opacity: f32,
        tool_hover: Color,
        /// ✓ and ✕.
        action: f32,
        action_radius: f32,
        cancel_line: Color,
    }
}

tokens! {
    /// A message over the 3D view or a page.
    NoticeLook {
        radius: f32,
        shadow: Vec<ShadowLayer>,
        prompt_radius: f32,
        prompt_shadow: Vec<ShadowLayer>,
        info: NoticeTone,
        success: NoticeTone,
        warning: NoticeTone,
        danger: NoticeTone,
        /// What a tool waits for.
        prompt: NoticeTone,
    }
}

tokens! {
    NoticeTone {
        fill: Color,
        line: Color,
        text: Color,
        /// Its ✕.
        close: Color,
    }
}

tokens! {
    /// A dialog's or page's buttons with a label.
    ButtonLook {
        weight: f32,
        height: f32,
        padding: f32,
        /// A button beside the main one.
        secondary: Color,
        secondary_hover: Color,
        outline: Color,
        /// The button that closes a modal dialog without doing anything.
        cancel: Color,
        cancel_hover: Color,
        cancel_text: Color,
        /// Disabled: the main button's fill and the kinds' texts.
        off: Color,
        off_text: Color,
        secondary_off_text: Color,
        cancel_off_text: Color,
        danger_off_text: Color,
        /// Laid over `danger.fill`.
        danger_hover: Color,
        danger_pressed: Color,
    }
}

tokens! {
    /// The toolbar's buttons.
    ToolLook {
        weight: f32,
        /// Fill of a running tool.
        on: Color,
        on_hover: Color,
        /// The same for a sketch tool with an arrow.
        sketch_on_hover: Color,
        /// Of a split tool's arrow while the pointer is on either half.
        arrow: Color,
        pressed: ToolPressed,
        /// Corners of an icon button outside the toolbar.
        page_radius: f32,
        /// Of a tool with its name: between icon and name as seen, and at the sides.
        label_gap: f32,
        /// What an icon that isn't a toolbar's own leaves free at its side.
        icon_room: f32,
        label_left: f32,
        label_right: f32,
        /// The line between groups of tools, and the room on each side of it.
        line_width: f32,
        line_height: f32,
        line_margin: f32,
    }
}

tokens! {
    /// Lines of lists and trees.
    RowLook {
        hover: Color,
        radius: f32,
        /// From a hand-made list's edge to its lines' fills.
        side: f32,
        /// Under a row that belongs with the selected one.
        related_line: Color,
        /// The row whose dialog is open.
        edited_weight: f32,
    }
}

tokens! {
    /// Right-click menus and the menus of buttons; `inset` is the room around the rows, `corner` a row's radius.
    MenuLook {
        row: f32,
        text: f32,
        inset: f32,
        corner: f32,
        hover: Color,
        /// The row in use, in menus that mark it with a fill.
        checked: Color,
        /// The line between groups of commands.
        separator: Color,
        /// A button's menu: the text's colour and the least width.
        dropdown_text: Color,
        dropdown_width: f32,
        /// A field's list.
        select_text: Color,
        /// Said beside a name.
        note: Color,
        /// "beta" beside a command.
        badge: Color,
        arrow: Color,
        /// A shortcut's key.
        key_line: Color,
        /// The lists of fields: the row under the pointer or keyboard, else the one in use.
        select: MenuOn,
        /// The lists of the preferences and the dialogs outside the document.
        native: MenuOn,
    }
}

tokens! { MenuOn { fill: Color, text: Color } }

tokens! {
    /// The Documents page.
    StartLook {
        /// The page that lists the documents.
        page: Color,
        page_line: Color,
        page_radius: f32,
        /// The ground around the page.
        bar: Color,
        bar_line: Color,
        /// The panel of details beside the page.
        side: Color,
        side_line: Color,
        /// The text size of small notes.
        caption: f32,
        /// The text size of the page's title.
        title: f32,
        title_weight: f32,
        quiet: Color,
        /// The line between the page and the panels beside it.
        split: Color,
        split_line: f32,
        nav: StartNav,
        create: StartCreate,
        search: StartSearch,
        table: StartTable,
        tile: StartTile,
        switch: StartSwitch,
        panel: StartPanel,
    }
}

tokens! {
    StartNav {
        height: f32,
        label_height: f32,
        side: f32,
        inset: f32,
        gap: f32,
        radius: f32,
        text: f32,
        label_text: f32,
        on_weight: f32,
        mark: f32,
        on: Color,
        on_text: Color,
        hover: Color,
    }
}

tokens! {
    StartCreate {
        width: f32,
        height: f32,
        radius: f32,
        fill: Color,
        hover: Color,
        text: Color,
        ring: Color,
    }
}

tokens! {
    StartSearch {
        width: f32,
        height: f32,
        radius: f32,
        fill: Color,
        line: Color,
        focus: Color,
        focus_line: f32,
        hover: Color,
    }
}

tokens! {
    StartTable {
        text: f32,
        line: Color,
        hover: Color,
        on: Color,
        head_text: f32,
        head_weight: f32,
        head_ink: Color,
        head_line: Color,
        head_hover: Color,
        /// The line one drags to make a column wider.
        divider: Color,
        divider_width: f32,
        /// The arrow of the column it is sorted by.
        sort: Color,
        /// The arrow's other direction.
        sort_other: Color,
        /// The arrow of a column under the pointer that isn't sorted by.
        sort_idle: Color,
    }
}

tokens! {
    StartTile {
        /// A document's tile; its picture's corners run beside it.
        radius: f32,
        /// A folder's tile, with no picture in it.
        folder_radius: f32,
        /// A folder's picture.
        folder: Color,
        fill: Color,
        line: Color,
        /// The ground behind a document's picture.
        picture: Color,
        shadow: Vec<ShadowLayer>,
    }
}

tokens! {
    /// The panel beside the page: details, properties, versions, notes.
    StartPanel {
        /// The text size of the document's name.
        name: f32,
        name_weight: f32,
        /// The text size of a section's heading.
        heading: f32,
        heading_line: f32,
        heading_weight: f32,
        heading_ink: Color,
        /// The text size of a value.
        value: f32,
        value_weight: f32,
        line: Color,
        title_line: Color,
        title_height: f32,
        title_side: f32,
        gap: f32,
        box_line: Color,
    }
}

tokens! {
    StartSwitch {
        radius: f32,
        on: Color,
        hover: Color,
        line: Color,
    }
}

tokens! {
    /// A field that opens a list, in the preferences and the dialogs outside the feature dialog.
    SelectLook {
        height: f32,
        radius: f32,
        left: f32,
        right: f32,
        text: f32,
        fill: Color,
        hover: Color,
        line: Color,
        arrow: Color,
        focus: Color,
        /// Around the focused field, outside its line.
        focus_ring: Color,
        /// One without a box, on a line.
        flat: SelectFlat,
    }
}

tokens! { SelectFlat { height: f32, side: f32, radius: f32, fill: Color, line: Color, text: Color } }

tokens! {
    /// The bar in the feature list that rolls the part back: under the pointer, and with the keyboard.
    RollbackLook { height: f32, radius: f32, grip_width: f32, grip_height: f32, hover: Color, focus: Color }
}

tokens! {
    /// A shortcut's keys, in menus and tooltips.
    KeysLook {
        style: KeyStyle,
        height: f32,
        /// The line of text they stand on the foot of.
        line: f32,
        min_width: f32,
    }
}

choices! {
    /// An empty page shows the app's mark, or the sign of the place it is.
    EmptyArt { Mark = "mark", Place = "place" }
}
tokens! {
    /// A page or panel with nothing on it yet: a picture and a line of text under it.
    EmptyLook {
        art: EmptyArt,
        art_size: f32,
        /// The picture of a panel, for each place alike.
        panel_art: f32,
        art_ink: Color,
        gap: f32,
        text: f32,
        line: f32,
        ink: Color,
        /// The widest its text gets before it wraps.
        width: f32,
    }
}
tokens! {
    /// What shows that something is loading or how far it is.
    ProgressLook {
        /// A window whose document still opens.
        page: Color,
        /// Over what is there already.
        veil: Color,
        ring: Color,
        /// The part of the ring that turns.
        arc: Color,
        /// The ring's radius, as a share of its box.
        radius: f32,
        /// The ring's width, as a share of its radius.
        stroke: f32,
        /// The turning part's ends.
        ends: ArcEnds,
        /// The box of a page's ring, of a list row's and of the one over the 3D view.
        large: f32,
        /// The box of a list row's ring.
        small: f32,
        /// The box of the ring over the 3D view.
        view: f32,
        /// From the page's ring to its text.
        gap: f32,
        /// How far that text moves up into the ring's box.
        lift: f32,
        text: f32,
        ink: Color,
        /// Under the ring over the 3D view.
        pill: Color,
        pill_size: f32,
        pill_radius: f32,
        pill_shadow: Vec<ShadowLayer>,
        bar_width: f32,
        bar_height: f32,
        bar_track: Color,
        bar_fill: Color,
        /// The steps of a running job.
        done: Color,
        /// A step still to come.
        waiting: Color,
        /// A step that went wrong.
        failed: Color,
    }
}
choices! { ArcEnds { Flat = "flat", Round = "round" } }

tokens! {
    TooltipLook {
        /// The name's band, which is all of a short tooltip.
        height: f32,
        padding: f32,
        radius: f32,
        /// Around a dialog control's text, which has no body.
        side: f32,
        top: f32,
        bottom: f32,
        /// The widest a tooltip gets before its text wraps.
        width: f32,
        shadow: Vec<ShadowLayer>,
    }
}

tokens! {
    Surface {
        /// The window behind everything.
        app: Color,
        /// Panels, toolbars, feature dialogs.
        panel: Color,
        /// Menus, popovers, modal dialogs.
        raised: Color,
        /// Fields, dropdowns, the track of segmented tabs.
        control: Color,
        /// The head of a table or of a group of rows.
        band: Color,
        /// A box set into a panel: a picture's ground, a list's empty part.
        well: Color,
        /// A page's ground beside its cards, a field that can only be read.
        quiet: Color,
        /// The fill of tooltips.
        tooltip: Color,
        /// Over the window behind a modal dialog.
        backdrop: Color,
        /// A button that is switched on.
        switched: Color,
        /// A field that takes what is picked next.
        picking: Color,
        /// The strip with a table's row and column names.
        strip: Color,
        /// The bar at the top of a drawing's panel.
        bar: Color,
        /// The head of a group in a long list.
        group: Color,
        /// A row under the pointer in the lists of the Release and Export forms.
        choice: Color,
        /// A tool that is switched on in a drawing's panel.
        tool_on: Color,
        /// The box with a hint at the top of a drawing's panel.
        callout: Color,
        /// The name tag of what was picked in a drawing's form.
        chip: Color,
        /// A box that explains something.
        info: Color,
        /// The line of a drawing's panel that says what to pick next.
        next: Color,
        /// Every second row of a long table, and the ground of a list of pages.
        stripe: Color,
        /// The fill of a mark that shows where a dragged row goes.
        drop: Color,
    }
}

tokens! {
    /// Fills laid on a surface.
    State {
        hover: Color,
        pressed: Color,
        selected: Color,
        /// Belongs to the selected item: the sketch of a selected extrude.
        related: Color,
    }
}

tokens! {
    Text {
        /// Everything that is read first.
        primary: Color,
        /// Notes, units, labels beside a value.
        secondary: Color,
        /// Placeholders, counts, rolled-back features.
        faint: Color,
        /// The name of a setting, a dialog's explanations.
        label: Color,
        /// A field's hint, a small mark beside a text.
        hint: Color,
        /// Units, dates and other words that stand back.
        quiet: Color,
        /// On `accent.fill` and the other solid tones.
        on_accent: Color,
        /// On `state.selected`.
        selected: Color,
        /// What opens something when clicked.
        link: Color,
        /// Text that does something: "Learn more", a name that opens a list.
        action: Color,
        /// What is wrong with a value, beside its field.
        invalid: Color,
        /// A dropdown's arrow, a slider's track, a short line between two fields.
        mark: Color,
        /// Text at full strength: what was typed, and the arrow beside it.
        strong: Color,
        /// The cross on a value that is refused.
        refused: Color,
        /// What an export still needs, and the outline of its field.
        missing: Color,
        /// The line under a preview, and the signs of the drawing's panels.
        caption: Color,
        /// The small signs between a drawing panel's rows.
        sign: Color,
        /// The text in a box that explains something.
        info: Color,
        /// The small signs for a value's precision and tolerance.
        rounding: Color,
        /// The name of a drawing panel's table and what it holds.
        heading: Color,
        /// A unit or a remark beside a value.
        unit: Color,
    }
}

tokens! {
    /// What an icon file's roles are drawn in.
    Icon {
        /// What the tool makes or changes.
        primary: Color,
        /// What was there before.
        secondary: Color,
        /// The same for thin lines: the same tone in the new look, a stronger one in Classic.
        secondary_line: Color,
        /// One quiet glyph or bar on its own: an empty page's art, a workflow's links, a scrollbar under the pointer.
        quiet: Color,
        /// A part that stands out.
        accent: Color,
        /// A tick or another good sign.
        success: Color,
        /// A warning sign.
        warning: Color,
        /// A fault, or something that deletes.
        danger: Color,
        /// The X axis.
        axis_x: Color,
        /// The Y axis.
        axis_y: Color,
        /// The Z axis.
        axis_z: Color,
    }
}

tokens! {
    Border {
        /// Dividers and panel outlines.
        subtle: Color,
        /// A control's outline, where it says that something is a control.
        control: Color,
        /// Around a field or a table.
        field: Color,
        /// Between the parts of a dialog.
        divider: Color,
        /// Around a box that holds a list.
        frame: Color,
        focus: Color,
        /// The line under a dialog's head and above its buttons.
        rule: Color,
        /// The line beside a dialog's list of folders, and a small label's fill.
        pane: Color,
        /// Around a box that has to stand out from its panel.
        strong: Color,
        /// Round what belongs to the thing under the pointer.
        related: Color,
        /// Round what is being edited in place, and beside warnings that stay.
        editing: Color,
        /// Around a drawing panel's button that is switched on.
        switched: Color,
        /// Around a list of what has been picked in the view.
        picked: Color,
        /// Around a search field that is joined to its list.
        search: Color,
        /// Around a box that explains something.
        info: Color,
        /// Around a box that warns, and what is out of date.
        warning: Color,
        /// Around the active part of a drawing's panel, and its title.
        pane_active: Color,
        /// Around and in a tick box that is on.
        tick: Color,
        /// Around a colour that can be picked, and a box with a list of settings.
        swatch: Color,
        /// Between the rows of a table in a drawing's panel.
        row: Color,
        /// Around a tick box that is off.
        tick_off: Color,
        /// Around the drawing editor's rulers.
        ruler: Color,
    }
}

tokens! {
    Action {
        fill: Color,
        hover: Color,
        pressed: Color,
        text: Color,
    }
}

tokens! {
    Tone {
        /// A solid badge or button; text on it is `text.on-accent`.
        fill: Color,
        /// An alert's or chip's background.
        soft: Color,
        outline: Color,
        /// On `soft` and on panels.
        text: Color,
    }
}

tokens! {
    Opacity {
        /// An icon or a control that can't be used.
        disabled: f32,
        /// Text, or a control with a label, that can't be used: it can still be read.
        label: f32,
        /// Something hidden or suppressed that is still listed.
        muted: f32,
        /// An item being dragged.
        ghost: f32,
        /// A chip's fill, made from the colour it stands for.
        soft: f32,
        /// What lies over the window behind a modal dialog.
        backdrop: f32,
    }
}

tokens! {
    Font {
        /// Families in order: the first that has the character.
        ui: Vec<String>,
        /// The same for measured values and code.
        mono: Vec<String>,
        size: FontSize,
        weight: FontWeight,
        line: FontLine,
    }
}

tokens! {
    /// In points.
    FontSize {
        /// Notes, badges, a shortcut's keys.
        caption: f32,
        /// Labels and small buttons.
        label: f32,
        /// All other text.
        body: f32,
        /// A dialog's or panel's title.
        title: f32,
        /// A page's heading.
        heading: f32,
    }
}

tokens! {
    FontWeight {
        /// All other text.
        regular: f32,
        /// Labels, buttons, titles.
        medium: f32,
        /// Headings.
        bold: f32,
    }
}

tokens! {
    /// Line heights, as a multiple of the font size.
    FontLine {
        /// One line in a control.
        tight: f32,
        /// Text of several lines.
        normal: f32,
    }
}

tokens! {
    Space {
        /// Between the shapes of neighbours.
        xxs: f32,
        /// Between an icon and its name in small places; around the rows of a menu.
        xs: f32,
        /// Between the parts of one control, and between settings.
        sm: f32,
        /// At the sides of a panel's rows.
        md: f32,
        /// At the sides of a dialog.
        lg: f32,
        /// Between the sections of a page.
        xl: f32,
    }
}

tokens! {
    /// The rounding's steps; what wraps an item adds its room (`radius.md + menu.inset`).
    Radius {
        /// Items of the size `size.xs`.
        xs: f32,
        /// Items of the size `size.sm`.
        sm: f32,
        /// Items of the size `size.md`.
        md: f32,
        /// Messages. Items stay at `radius.md`, however high they are.
        lg: f32,
        /// Tiles with a rounded picture in them.
        xl: f32,
        /// Round things.
        full: f32,
        /// Checkboxes, chips, badges.
        small: f32,
        /// Buttons, fields, rows.
        control: f32,
        /// The least a control's corner measures where the screen names its own.
        least: f32,
        /// Menus, popovers, tooltips.
        popup: f32,
        /// Floating panels and dialogs.
        panel: f32,
    }
}

tokens! {
    /// One size of an item: height, rounding, side room, text and icon go together.
    Step { height: f32, radius: f32, side: f32, text: f32, icon: f32 }
}

tokens! {
    /// How wide things are that many places share, in points.
    Width {
        /// The column of a list's tick, arrow or cross.
        slot_sm: f32,
        /// The same column where the sign is a small button.
        slot_md: f32,
        /// The same column where the sign stands with room on both sides.
        slot_lg: f32,
        /// A field for a number of two or three digits.
        field_xs: f32,
        /// A field for a number with its unit.
        field_sm: f32,
        /// A field for a longer number, and a short dropdown.
        field_md: f32,
        /// A field for a word, and a dropdown.
        field_lg: f32,
        /// A field for a few words.
        field_xl: f32,
        /// A field that stands by itself in a small dialog: a name.
        field_wide: f32,
        /// A dropdown at the end of a setting's line.
        setting: f32,
        /// The names at the left of a dialog's settings: short ones.
        label_sm: f32,
        /// Such names in one or two words.
        label_md: f32,
        /// Such names in several words.
        label_lg: f32,
        /// A column of a table the user fills in.
        column: f32,
        /// A list that opens beside a dialog, a dialog's left side, a small dialog.
        pane: f32,
        /// The column of a small arrow alone.
        slot_xs: f32,
        /// A menu of long names, a small panel over the view.
        popup: f32,
        /// A panel that hangs from a button: notifications, the advanced search.
        panel: f32,
        /// The left part of a release's page: its fields.
        form: f32,
        /// A panel of tables: mass properties, the sheets to choose from.
        panel_wide: f32,
        /// The boxes that find a tool or a part.
        finder: f32,
        /// A finder's left column.
        finder_list: f32,
        /// How wide a page of settings grows at most.
        page: f32,
    }
}

tokens! {
    /// How big windows open, in points.
    WindowSize {
        /// Preferences, company settings, shortcuts: how wide the window opens.
        page_width: f32,
        /// How high it opens.
        page_height: f32,
        /// A document's window: how wide it opens.
        document_width: f32,
        /// How high it opens.
        document_height: f32,
        /// No smaller than this, however it is dragged.
        least_width: f32,
        /// No lower than this.
        least_height: f32,
    }
}

tokens! {
    /// Pictures of parts, tabs and documents, in points.
    Picture {
        /// A picture in a list, how wide.
        width: f32,
        /// A picture in a list, how high.
        height: f32,
        /// The picture of one part or tab in a dialog, how wide.
        large_width: f32,
        /// The picture of one part or tab in a dialog, how high.
        large_height: f32,
    }
}

tokens! {
    /// The sides of small drawings that stand outside a button or a row, in points.
    GlyphSize {
        /// A dot: something is new, out of date, chosen.
        dot: f32,
        /// The larger dot: an end of a line, a round choice.
        dot_lg: f32,
        /// A list's small arrow, the smallest that can be told.
        xs: f32,
        /// Beside small text.
        sm: f32,
        /// Beside text.
        md: f32,
        /// A round badge, a cross that closes.
        lg: f32,
        /// An icon by itself: help, calculate, more.
        xl: f32,
    }
}

tokens! {
    Size {
        /// Key chips, badges, count marks.
        xs: Step,
        /// Table rows, chips in a field, small buttons inside a field or row.
        sm: Step,
        /// Buttons, fields, dropdowns, menu items, list and tree rows, tabs, tool and rail buttons.
        md: Step,
        /// Rows with two lines or a picture, section and panel headers.
        lg: Step,
        /// Dialog headers, large tiles' foot.
        xl: Step,
        /// A button's or field's height.
        control: f32,
        /// The same for small ones.
        control_small: f32,
        row: f32,
        /// The toolbar's height.
        toolbar: f32,
        /// The width of the strips of buttons at the window's sides.
        rail: f32,
        /// An icon in a field or row.
        icon_small: f32,
        icon: f32,
        /// A tool's icon in the toolbar.
        icon_tool: f32,
        border: f32,
        /// The thick line under the tab in use, and where something dragged goes.
        border_strong: f32,
        focus_ring: f32,
        /// Between the hover, pressed and selected shapes of neighbours; only drawn, their hit areas meet.
        item_gap: f32,
    }
}

tokens! {
    Shadow {
        /// A raised part of a control: a switch's thumb, the chosen tab.
        control: Vec<ShadowLayer>,
        /// Floating panels, the toolbar, feature dialogs.
        panel: Vec<ShadowLayer>,
        /// Menus, popovers.
        popup: Vec<ShadowLayer>,
        /// Modal dialogs.
        dialog: Vec<ShadowLayer>,
    }
}

tokens! {
    /// In milliseconds. Nothing in the app moves with these yet: states switch at once, and hover delays are behaviour.
    Motion {
        /// A panel or menu that moves.
        fast: f32,
        /// A page or a longer way.
        normal: f32,
        /// The longest.
        slow: f32,
    }
}

tokens! {
    View3d {
        /// Behind the parts.
        background: Color,
        /// The gray around a drawing's sheet.
        sheet_surround: Color,
        /// The origin and point bodies.
        origin: Color,
        highlight: Highlight,
        edge: Edge,
        point: Point,
        plane: Plane,
        region: Region,
        select_box: SelectBox,
        sketch: SketchLines,
        dimension: Dimension,
        tool: ToolBody,
        handle: Handles,
        mate: MateSign,
        compare: CompareLook,
        sheet: SheetMarks,
        error: ErrorLook,
        debug: Debug3d,
        axis: Axes,
        cube: ViewCube,
        /// Every face in the hidden-line view.
        unshaded_face: Color,
        part: PartColors,
        light: Light3d,
        section: SectionFace,
        callout: Callout,
        sketch_tool: SketchTool,
        other_ink: OtherInk,
        sketch_mark: SketchMarks,
        tile: Tiles,
    }
}

tokens! {
    /// Faces, edges and outlines under the pointer or picked.
    Highlight {
        /// Lines, edges and points.
        hover: Color,
        selected: Color,
        /// The entity of a dialog's hovered chip.
        chip: Color,
        /// The same on faces, parts and regions.
        hover_fill: Color,
        selected_fill: Color,
        chip_fill: Color,
        /// A hidden part whose row is selected.
        ghost: Color,
        /// How it lies over a line or a point.
        mark: Mark,
    }
}

tokens! {
    Edge {
        /// A part's edges in the shaded modes.
        shaded: Color,
        /// In the hidden-line and wireframe modes.
        unshaded: Color,
        /// The edges behind a part, shaded and unshaded.
        hidden: Color,
        /// The same in the hidden-line modes.
        hidden_unshaded: Color,
        /// "Highlight boundary edges": a surface's open edges.
        boundary: Color,
        /// Around a part that a feature removes.
        removed: Color,
        /// An unlit part edge's opacity.
        ink: f32,
        /// A part's edges: this colour plus a share of the part's own (in linear light).
        part_base: Color,
        /// How much of the part's own colour its edges take.
        part_share: f32,
        /// The same on a very dark part.
        dark_part_base: Color,
        /// How much of the part's own colour they take there.
        dark_part_share: f32,
    }
}

tokens! {
    /// The marker on a vertex or an edge's midpoint.
    Point {
        hover: Marker,
        selected: Marker,
        /// Hovered, on a selected edge.
        hover_on_selected: Marker,
    }
}

tokens! {
    Marker {
        /// Its fill.
        disc: Color,
        ring: Color,
        /// The point in its middle.
        center: Color,
    }
}

tokens! {
    Plane {
        fill: Color,
        outline: Color,
        text: Color,
        /// Round the name, so that a part's edge doesn't run through it; width in px, 0: none.
        rim: Color,
        rim_width: f32,
        /// Laid over the fill of a selected plane.
        selected: Color,
        /// The selected plane's name, on that fill.
        selected_text: Color,
        /// The same for a plane picked in an open dialog's field.
        picked: Color,
        /// The room between a plane's edges and its name, px.
        name_inset: f32,
        /// The corners' radius, a share of the shorter side; 0: square corners.
        corner: f32,
        /// The border's width in px.
        width: f32,
        /// What resizes a selected plane, at its corners: at rest, under the pointer, and the rim round it.
        handle: Color,
        handle_hover: Color,
        handle_rim: Color,
        /// Its width in px without the rim; 0: an open ring.
        handle_size: f32,
    }
}

tokens! {
    Region {
        /// Closed regions of the sketch being edited.
        fill: Color,
        /// A selected region of the sketch being edited.
        selected: Color,
        /// A region picked outside sketch mode.
        picked: Color,
    }
}

tokens! {
    /// The box dragged over the view: its line's colour, and how strong the line and the pixel beside it are.
    SelectBox {
        /// Dragged to the right: takes what lies wholly inside.
        window: Color,
        /// Dragged to the left: takes what it touches.
        crossing: Color,
        /// Zoom to window.
        zoom: Color,
        line: f32,
        /// How strong the pixel beside the line is.
        soft: f32,
    }
}

tokens! {
    SketchLines {
        /// Lines that can't move any more.
        defined: Color,
        /// Lines that can still move.
        under_defined: Color,
        /// The open sketch's frame, and its name on that.
        frame: Color,
        /// The open sketch's name, on its frame.
        name: Color,
        /// Lines whose constraints contradict each other.
        conflict: Color,
        /// Sketches that aren't being edited, and wire bodies.
        inactive: Color,
        /// A spline's handles.
        handle: Color,
        /// The middle of the piece Trim would take.
        trim: Color,
        /// The line picked in the Mirror tool.
        mirror: Color,
    }
}

tokens! {
    Dimension {
        /// One that sets a size.
        driving: Color,
        /// One that only shows a size.
        driven: Color,
        /// The lines of the one under the pointer, and of a picked one.
        hover: Color,
        selected: Color,
        /// A hole's callout.
        callout: Color,
    }
}

tokens! {
    /// What one drags in the 3D view: arrows, rings, the move triad, a section's handles.
    Handles {
        idle: Stroke,
        /// The same where it stands back: the explode triad, a rotation's idle ring.
        quiet: Stroke,
        hovered: Stroke,
        dragged: Stroke,
    }
}

tokens! {
    Stroke {
        outline: Color,
        /// Between its outlines.
        middle: Color,
    }
}

tokens! {
    /// A mate's sign: its coloured part, that of an inactive mate, and the square behind a hovered or selected one.
    /// `paper` and `ink` are its white parts and its strokes, and a connector's disc.
    MateSign {
        fill: Color,
        /// The coloured part of a mate that is off.
        inactive: Color,
        /// Its white parts.
        paper: Color,
        ink: Color,
        hover: Color,
        selected: Color,
        hover_on_selected: Color,
    }
}

tokens! {
    /// What only one of two compared versions has.
    CompareLook {
        /// Only the older one has it.
        base: Color,
        /// Only the newer one has it.
        target: Color,
    }
}

tokens! {
    /// What is hovered, picked or drawn on a drawing's sheet, which is white paper in every theme.
    SheetMarks {
        hover: Color,
        selected: Color,
        /// What belongs to the hovered or selected thing: a section's cut line, a view's origin, a table's grips.
        related: Color,
        /// The middle of a circle being moved.
        center: Color,
        /// The other members of a group of annotations, and the glow round them.
        group: Color,
        /// The glow round them.
        group_halo: Color,
        /// The rim of a selected annotation's diamonds.
        rim: Color,
        /// The edge of a selected note's grips.
        grip_edge: Color,
        /// A tool's own lines while it is used.
        drawn: Color,
        /// The points and jogs of a tool's outline.
        mark: Color,
        /// The point under the pointer, and for the tools that only take points, with a rim.
        snap: Color,
        /// The same for tools that only take points.
        point: Color,
        point_rim: Color,
        /// Where a note's leader takes hold: a point, or somewhere on a line.
        anchor: Color,
        on_line: Color,
        /// The line that the pointer keeps to, and the cross on it.
        guide: Color,
        /// The cross on it.
        guide_cross: Color,
        /// A view being placed: its lines, a detail's, and its frame.
        ghost: Color,
        /// A detail view's lines.
        ghost_detail: Color,
        /// Its frame.
        ghost_frame: Color,
        /// The cells of a table: while dragging over them, and selected.
        cells_dragged: Color,
        /// A table's selected cells.
        cells: Color,
        /// What can't be done here, and an annotation that has lost its reference.
        error: Color,
        /// An annotation that has lost its reference.
        dangling: Color,
    }
}

tokens! {
    /// The preview of a body that a Remove or Intersect cuts with.
    ToolBody {
        fill: Color,
        /// The same when the feature failed.
        failed: Color,
    }
}

tokens! {
    ErrorLook {
        line: Color,
        /// A failed feature's instances that aren't in the result.
        ghost: Color,
        /// Its part of the result, laid over the shading.
        part: Color,
    }
}

tokens! {
    /// The lines and dots beside the versions in the history.
    VersionGraph {
        /// The open workspace's line.
        line: f32,
        /// The other workspaces' lines, and those between two workspaces.
        line_other: f32,
        /// A version's dot: its radius.
        version: f32,
        /// A change's dot: its radius.
        change: f32,
        /// The dot of Start, and of the point a branch came from: its radius.
        start: f32,
        /// The ring of a workspace's newest state: its outer radius.
        workspace: f32,
        /// The hole in that ring: its radius.
        hole: f32,
        /// The bar under Start: how thick it is.
        bar: f32,
    }
}

tokens! {
    /// What FeatureScript's debug() shows.
    Debug3d {
        line: Color,
        /// A point it shows.
        point: Color,
    }
}

tokens! {
    Axes {
        /// The X axis.
        x: Color,
        /// The Y axis.
        y: Color,
        /// The Z axis.
        z: Color,
    }
}

tokens! {
    ViewCube {
        /// Its six faces.
        face: Color,
        /// Edges, corners and arrows.
        frame: Color,
        /// What the pointer is on.
        highlight: Color,
        /// The faces' names.
        label: Color,
        solid: SolidCube,
    }
}

tokens! {
    /// The new look's bevelled cube; its axes are `view3d.axis`.
    SolidCube {
        /// Under the parts' light (`view3d.light`).
        body: Color,
        /// How much of that light's shade the faces take (0: none, all the body's colour).
        shade: f32,
        /// How much more light the bevels catch.
        rim: f32,
        outline: Color,
        /// The faces' names.
        label: Color,
        /// Laid over the face, edge or corner under the pointer: see-through, so the body's shading stays.
        hover: Color,
        /// A hovered arrow.
        hover_strong: Color,
        arrow: Color,
    }
}

tokens! {
    /// The default parts' colours, in the order parts get them.
    PartColors {
        /// The first part.
        first: Color,
        /// The second part.
        second: Color,
        /// The third part.
        third: Color,
        /// The fourth part.
        fourth: Color,
        /// The fifth part.
        fifth: Color,
        /// The sixth part.
        sixth: Color,
        /// The seventh part.
        seventh: Color,
        /// The eighth part.
        eighth: Color,
    }
}

tokens! {
    /// The light on parts, in shares of a part's own colour.
    Light3d {
        /// How much of this light shows; 0: one plain light.
        soft: f32,
        /// From above.
        sky: f32,
        /// Thrown back from below.
        ground: f32,
        /// The main light.
        key: f32,
        /// How far the key light reaches round a part.
        wrap: f32,
        /// The light that softens the shadows.
        fill: f32,
        rim: f32,
        /// How much of the preferences' specular light shines, so that a pale part doesn't burn out to white.
        gloss: f32,
        /// The parts' shadow on the ground.
        shadow: f32,
        /// How much darker it is where a part touches the ground.
        contact: f32,
        /// How much lighter the ground is round the parts, so that their shadow shows on a dark one.
        pool: f32,
    }
}

tokens! {
    /// A cut face: its outline's share of the part's colour and ink, its hatch and the section plane's tint over it.
    SectionFace {
        edge: f32,
        /// How dark the outline is.
        ink: f32,
        /// How strong the hatch is.
        hatch: f32,
        /// How strong the plane's colour over it is.
        tint: f32,
    }
}

tokens! {
    /// A label on a part or beside it (a hole's callout), and the rim that keeps it readable on both.
    Callout { text: Color, rim: Color }
}

tokens! {
    /// A sketch's colours where the part behind it is light in a dark theme, or dark in a light one: they follow what
    /// lies behind them, not the theme.
    OtherInk {
        sketch: SketchLines,
        dimension: Dimension,
        tool: SketchTool,
        /// What is under the pointer or picked.
        hover: Color,
        selected: Color,
        /// The entity of a dialog's hovered chip.
        chip: Color,
        /// The thin edge round its lines, points and values.
        rim: Color,
    }
}

tokens! {
    /// What a sketch's tools draw: values and dimension lines, the geometry being drawn, a trimmed path, a readout's box.
    SketchTool {
        ink: Color,
        arrow: Color,
        /// The geometry being drawn.
        preview: Color,
        /// The path being trimmed.
        path: Color,
        /// The dashes and squares that show what a point lines up with.
        inference: Color,
        /// What belongs to the constraint or value under the pointer.
        related: Color,
        box_fill: Color,
        box_edge: Color,
        box_text: Color,
    }
}

tokens! {
    /// The sizes an open sketch is drawn with, in logical px. Its curves' own width is the user's (Graphics preferences).
    SketchMarks {
        /// Dimensions, guides, the frame.
        thin: f32,
        /// A dimension that is hovered or picked.
        thin_lit: f32,
        /// The band of what a tool would take.
        band: f32,
        /// The ends of lines and curves.
        dot: f32,
        /// A point of its own and a spline's handle, and the ring they are.
        hollow: f32,
        ring: f32,
        /// Any point hovered, picked or snapped to.
        lit: f32,
        /// How far the rim on parts reaches past lines, points and values.
        rim: f32,
    }
}

tokens! {
    /// The tiles of a sketch's constraints.
    Tiles {
        radius: f32,
        idle: Tile,
        hover: Tile,
        selected: Tile,
        /// To geometry outside the sketch.
        external: TileStates,
        conflict: TileStates,
    }
}

tokens! { TileStates { idle: Tile, hover: Tile, selected: Tile } }

tokens! {
    /// `edge` transparent: no border.
    Tile { fill: Color, ink: Color, edge: Color }
}

macro_rules! bridge {
    ($($(#[$doc:meta])* $field:ident),* $(,)?) => {
        /// The roles of today's screens (`theme::p()`), until they are migrated. New code uses the roles above.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Bridge<C> {
            $($(#[$doc])* pub $field: C),*
        }

        impl<C: Copy> Bridge<C> {
            pub fn map<D>(&self, f: impl Fn(C) -> D) -> Bridge<D> {
                Bridge { $($field: f(self.$field)),* }
            }
        }

        impl Token for Bridge<Color> {
            fn read(r: &mut Reader, key: &str) -> Option<Self> {
                $(let $field = Color::read(r, &join(key, stringify!($field)));)*
                Some(Self { $($field: $field?),* })
            }

            fn list(key: &str, _: &str, out: &mut Vec<Listed>) {
                out.push(Listed::follows(key));
            }
        }
    };
}

bridge! {
    /// Main window and viewport background (`--os-background-primary`).
    app_bg,
    /// Panels: feature list, toolbar, dialogs (`--os-panel-background--active`).
    panel,
    /// Popovers and menus (`--os-context-menu-background--idle`).
    panel_raised,
    /// Hovered buttons and icon buttons (`--os-icon-button-fill--hover`).
    panel_hover,
    /// Toggled-on icon buttons (`--os-icon-button-fill--selected`).
    panel_active,
    /// Toolbar tool hover (measured live: `#eaeaea`).
    tool_hover,
    /// Hover of a split tool group, both halves (`--os-icon-button-fill--hover-group`).
    tool_hover_group,
    /// Toolbar tool whose dialog is open (`--os-icon-button-fill--selected`).
    tool_active,
    /// Left and right panel rails (`--os-left-panel-background`).
    rail,
    /// Keyboard focus ring and focused form fields (`--os-focus`).
    focus,
    /// Rollback bar (`#cccccc` at brightness .9).
    rollback,
    /// Rolled-back feature rows (`--os-color-noreaster-200`).
    text_rolled_back,
    /// Invalid text: failed features, invalid dialog titles (`--os-text-invalid`).
    text_invalid,
    /// Feature dialog body (`--os-feature-dialog-background`, white at 95%).
    dialog_bg,
    /// Modal dialogs (Create Drawing, Select a part…): opaque white over a
    /// 50% black backdrop (live drawing/01, assembly/100).
    modal_bg,
    modal_backdrop,
    /// Tool search box (`--os-tool-search-button-fill--idle`).
    search_fill,
    /// Info alerts: fill, outline, text (`--os-info-*`).
    info_fill,
    info_outline,
    info_text,
    /// Error alerts: fill and outline (`--os-error-*`).
    error_fill,
    error_outline,
    /// Warning alerts: fill and outline (`--os-warn-*`).
    warn_fill,
    warn_outline,
    /// Boxed form field outline (`--os-form-field-outline`).
    field_outline,
    /// Context menu outline (`--os-context-menu-outline`).
    menu_outline,
    /// Inactive panels, the document bar (`--os-navbar-background`).
    panel_inactive,
    /// Dividers and panel outlines (`--os-outline-tertiary`).
    border,
    /// Input and button outlines (`--os-outline-secondary`).
    border_strong,
    /// Primary text (`--os-text-primary`).
    text,
    /// Secondary text (`--os-text-secondary`).
    text_muted,
    /// Inactive text, rolled-back features (`--os-tree-item-text--inactive`).
    text_faint,
    /// Onshape blue (`--os-accent-primary`).
    accent,
    /// Active tab titles and other emphasized text (`--os-emphasis-fill`;
    /// the tab's underline stays `accent`).
    emphasis,
    /// Primary button hover (`--os-button-fill-primary--hover`).
    accent_hover,
    /// Selected list rows (`--os-tree-item-background--selected`).
    accent_soft,
    /// Hovered list rows and menu items (`--os-tree-item-background--hover`).
    row_hover,
    /// Table header cells (`--os-background-septenary`: light #eaeaea like
    /// hovers, but #555 in dark; live dk-928).
    table_header,
    /// The column header over the focused or edited cell (live fv-1121 vs1-click: #d7d7d7).
    table_header_focus,
    /// `--os-background-senary`: white, #1c1c1c in dark. Table data cells and
    /// the open panel's strip button (live dk-928, dk-929, dk-961).
    bg_senary,
    /// The right strip's other buttons while a panel is open (#eaeaea; dark
    /// #1c1c1c like every strip button, live dk-929).
    strip_inactive,
    /// A disabled primary button on the account pages (Save theme…): fill
    /// and text: #1651b0 at 40 % (live prefs/00 #a2b9df; dk-904 #283f65 with
    /// #858585 in dark).
    button_disabled,
    button_disabled_text,
    /// Text links on the account pages ("Learn more about default units.";
    /// live dk-904: #b2ddf6 in dark).
    link,
    /// A selection (query) box while it takes the picks
    /// (`--os-info-background-secondary`; dark live dk-926).
    query_active,
    /// Feature rows related to the selected one, e.g. the sketch of a
    /// selected extrude (light sampled; dark live dk-926 rgb(9,32,70)).
    row_related,
    /// Tooltip fill (`--os-tooltip-fill`).
    tooltip,
    /// Bottom tab bar background (`--os-tab-bar-background`).
    tab_bar,
    /// Inactive tab (`--os-tab-bar-tab--inactive`).
    tab_inactive,
    /// Feature dialog accept check (`--os-feature-dialog-accept--idle`).
    accept,
    /// Feature dialog cancel X (`--os-icon-accent-cancel`).
    cancel,
    success,
    warning,
    error,
    info,
    /// Empty-state illustrations: notes, documents (`--os-icon-fill-quinary`, #eee; #555 in dark).
    illustration,
    /// Tree expanders and other grey glyphs (`--os-icon-fill-tertiary`, #666; #999 in dark).
    icon_tertiary,
    overlay_shadow,
}
