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
        typing: TypingLook,
        preview: PreviewLook,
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
        compare: ComparePage,
        prefs: PrefsLook,
        color_scale: ColorScaleLook,
        slide: SlideLook,
        print: PrintLook,
        release: ReleaseLook,
        progress: ProgressLook,
        tooltip: TooltipLook,
        view3d: View3d,
        bridge: Bridge<Color>,
        /// Typed-in colours of screens not migrated yet, by their Classic light value.
        bridge_hex: HexMap,
        drawing: DrawingLook,
        assembly: AssemblyLook,
        part_studio: PartStudioLook,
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

tokens! {
    /// Fields one types in, the code editor and scroll bars, as the widget library draws them.
    TypingLook {
        /// The wave under code that fails.
        error: Color,
        /// Under code that warns.
        warning: Color,
        /// Under code with a hint.
        note: Color,
        /// Behind the text selected in a field.
        picked: Color,
        /// That text.
        picked_text: Color,
        /// Behind the line numbers.
        gutter: Color,
        /// A line number.
        number: Color,
        /// The number of the line one types in.
        number_here: Color,
        /// Over the line one types in.
        line: Color,
        /// Over its number.
        line_number: Color,
        /// The handle of a scroll bar.
        thumb: Color,
        /// The same under the pointer.
        thumb_hover: Color,
        /// A comment in FeatureScript.
        comment: Color,
        /// Its operators and brackets.
        operator: Color,
        /// Its texts in quotes.
        string: Color,
        /// Its numbers.
        digits: Color,
        /// Its own words.
        keyword: Color,
        /// Its variables.
        variable: Color,
        /// The frame round a bracket and the one that closes it.
        bracket: Color,
        /// A place to fill in a snippet.
        blank: Color,
        /// The frame round it.
        blank_line: Color,
        /// Selected code.
        marked: Color,
        /// What the search found.
        found: Color,
        /// The frame of a line's messages.
        tip_line: Color,
        /// A line's time while the code has changed since.
        old_time: Color,
        /// The chosen notice under the code.
        notice_on: Color,
        /// A line's time on its heat, whose colours are one in every theme.
        time: Color,
        /// What stands under the whole time there.
        time_note: Color,
    }
}

tokens! {
    /// An imported file's tab: text, tables, pictures and PDFs.
    PreviewLook {
        /// Behind an imported file's picture, text and table.
        paper: Color,
        /// The words of a text or table there.
        ink: Color,
        /// A name or text of a JSON file.
        name: Color,
        /// A number, true, false or null there.
        value: Color,
        /// Around the pages of a PDF.
        ground: Color,
        /// The bar over them.
        bar: Color,
        /// The box of the page's number in it.
        field: Color,
        /// The line between two groups of its buttons.
        line: Color,
        /// A button of the bar under the pointer.
        hover: Color,
        /// Around the small picture of the page in view.
        picked: Color,
        /// The bar's words and signs.
        text: Color,
        /// The line beside the small pictures.
        side: Color,
        /// How wide such a picture is.
        page: f32,
    }
}

tokens! { FieldLook {
        style: FieldStyle,
        label: FieldLabel,
        /// A field of picks taking the next one.
        picking: Color,
        /// Behind a table's cell whose value fails.
        wrong_cell: Color,
        /// Under a field of the history's filter.
        line: Color,
        /// Behind the part of a date one types in.
        part: Color,
        /// Behind a date that doesn't exist.
        wrong_part: Color,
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
        /// The app's name beside its mark.
        wordmark: Color,
        switcher: TabSwitcher,
        /// From the edge of the page of shortcuts to the version in its foot.
        version_left: f32,
        /// The line over that version.
        version_line: Color,
        /// The button under the view cube while its menu is open.
        camera_open: Color,
        /// From the edges of the list card beside the rail to its rows, search field, dividers and rollback bar.
        list_side: f32,
    }
}

tokens! {
    /// The document's tabs under the 3D view.
    ShellTab {
        height: f32,
        top: f32,
        radius: f32,
        gap: f32,
        fill: Color,
        on: Color,
        text: Color,
        on_text: Color,
        on_line: Color,
        shadow: Vec<ShadowLayer>,
        on_shadow: Vec<ShadowLayer>,
        /// The + after the last tab.
        add: Color,
        /// The + where no tab can be added.
        add_off: Color,
        /// Behind the bar's buttons under the pointer.
        cell_hover: Color,
        /// A tab that has nothing to compare.
        compare_off: Color,
        /// A folder a dragged tab would go into.
        drop: Color,
        /// Under the names of the folders one is in.
        crumb_shadow: Vec<ShadowLayer>,
    }
}

tokens! {
    /// The card that Ctrl+Tab opens over the view: the tabs last used, with a picture each.
    TabSwitcher {
        fill: Color,
        line: Color,
        /// Behind the picture of the tab it would open.
        picked: Color,
        /// Over the rest of the window.
        backdrop: Color,
        shadow: Vec<ShadowLayer>,
    }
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
        /// How much further in than a button or a field bare text stands: titles, names, notes, a switch's label.
        text_inset: f32,
        /// How far a row reaches into `pad`.
        bleed: f32,
        /// Room above a selection field, and under the last one before another setting.
        selection_gap: f32,
        /// The least room between a name and the field, dropdown, button or switch beside it.
        name_gap: f32,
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
        /// The green ✓ beside a value in the view, hovered.
        accept_lit: Color,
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
        /// From the window's top edge to a wide one with a table.
        from_top: f32,
        /// A tick that is off and only shown.
        check_off: Color,
        /// Behind the message about an ID that is there twice.
        wrong_fill: Color,
        /// Around it.
        wrong_line: Color,
        /// Its words.
        wrong_text: Color,
        /// The tick's box in the head of a page's dialog.
        page_accept: Color,
        /// The cross beside it.
        page_cancel: Color,
        /// The title of the shortcuts.
        title_quiet: Color,
        /// The link beside it.
        link: Color,
        /// The corner of a property that was changed.
        edited: Color,
        /// From the window's left edge to the list of files to pick from.
        flyout_left: f32,
        /// From its top edge.
        flyout_top: f32,
        /// Over every other row of the properties of a document.
        stripe: Color,
        /// A tick of the import dialog.
        tick: Color,
        /// Behind a branch's name in a title.
        branch: Color,
        /// A branch's name there.
        branch_text: Color,
        /// Around the message about a name that is taken.
        taken_line: Color,
        /// The shadow of the toolbar's editor and of its groups.
        cast: Color,
        /// The words of the About dialog.
        about_text: Color,
        /// The app's name there.
        about_name: Color,
        /// A link there.
        about_link: Color,
        /// From the window's top edge to it.
        about_top: f32,
        /// To a dialog of a few rows.
        top_short: f32,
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
        /// A main button with nothing to do.
        rest: Color,
        /// The same under the pointer.
        rest_hover: Color,
        /// Its arrow part under the pointer.
        rest_arrow: Color,
    }
}

tokens! {
    /// The toolbar's buttons.
    ToolLook {
        weight: f32,
        /// Corners of a toolbar's button.
        radius: f32,
        /// From a toolbar's edge to its buttons.
        room: f32,
        /// Corners of a toolbar.
        bar_radius: f32,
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
        /// A row that takes what is dragged over it.
        drop: Color,
        /// The edge of a row that can't take it.
        refused: Color,
        /// Behind a part number beside a name.
        number: Color,
        /// The row of a feature's plane.
        plane: Color,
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
        /// Around a right-click menu in Classic; the new look has `border.subtle` round every menu.
        edge: Color,
        /// Around a button's menu in Classic.
        list_edge: Color,
        /// Around the lists of the preferences and the dialogs outside the document.
        native_edge: Color,
        /// Outside the ring round the field whose list is open, in Classic in the dark.
        ring_outside: Color,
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
        /// How wide the list of places at the left is.
        side_width: f32,
        /// The room at the right of the search field, for the menus.
        menus: f32,
        /// The band with the path of the open folder.
        crumbs: f32,
        /// The strip of panel buttons at the right: how wide.
        rail: f32,
        /// The room over its first button.
        rail_top: f32,
        /// A folder that a dragged document would go into.
        drop: Color,
        /// The row of a folder that is being named.
        choice: Color,
        /// The chip of a label in its field.
        label: Color,
        /// The chip with a version's state.
        state: Color,
        /// How far left of the pointer a dragged document's pill begins.
        ghost_left: f32,
        /// How far above it.
        ghost_top: f32,
        /// The list of folders in the Move dialog: how high.
        places: f32,
        /// The least room for typing beside the chips of labels.
        typing: f32,
        /// How wide the words are when a search finds nothing.
        nothing: f32,
        /// The notifications' distance to the window's right edge.
        notes_right: f32,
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
        /// A field of the advanced search: how wide.
        field: f32,
        /// The names before the fields.
        names: f32,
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
        /// A folder's name: how wide.
        name: f32,
        /// Every other column.
        column: f32,
        /// How far left of its column a workspace's name begins.
        branch_pull: f32,
        /// The list of columns to show: how wide.
        columns_menu: f32,
        /// Its search field.
        columns_search: f32,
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
        /// How wide a tile is.
        width: f32,
        /// How high a folder's is.
        folder_row: f32,
        /// How high a recent document's is.
        recent: f32,
        /// The one row of them.
        recent_band: f32,
        /// A recent document's picture: how wide.
        thumb_width: f32,
        /// How high.
        thumb_high: f32,
        /// The bigger picture shown over a document's small one: how wide.
        peek_width: f32,
        /// How high.
        peek_high: f32,
        /// Its tip.
        peek_tip: f32,
        /// The least room between it and the window's edge.
        peek_room: f32,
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
        /// How wide the panel is.
        width: f32,
        /// The fields of Properties: how wide.
        form: f32,
        /// The band under them with Apply.
        actions: f32,
        /// The document's picture: how wide.
        picture_width: f32,
        /// How high.
        picture_high: f32,
        /// The drawing of the empty notes.
        notes_art: f32,
        /// The drawing shown while nothing is chosen: how wide.
        art_width: f32,
        /// How high.
        art_high: f32,
        /// The versions' lines and dots beside their names.
        graph: f32,
        /// What was done, in the history: how wide.
        what: f32,
        /// The longest the account's name gets in the bar.
        account: f32,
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
        /// The list of what a search in a dialog finds: how tall at most.
        found: f32,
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
        /// The picture of a document without notes.
        notes: Color,
    }
}
tokens! {
    /// The scale over the part that says what an analysis' colours mean.
    ColorScaleLook {
        /// How wide its colours are.
        map: f32,
        /// The marks dragged to move an end of the scale.
        tick: f32,
        tick_ink: Color,
        /// The colour of what lies beyond an end.
        outside: f32,
        /// How far below the view's top it stands.
        top: f32,
        /// The value at an end, which a click changes.
        bound: Color,
        hover: Color,
    }
}
tokens! {
    /// The sliders of Isolate and Make transparent in Classic; elsewhere the line and the knob are the form's.
    SlideLook {
        /// The room it answers the pointer in.
        tall: f32,
        width: f32,
        /// The track that shows what the slider does, from clear to solid.
        band: f32,
        line: f32,
        knob: f32,
        /// Around the knob.
        rim: Color,
        /// Where the track starts to show what is clear.
        clear: Color,
    }
}
tokens! {
    /// The preferences and the dialogs they open.
    PrefsLook {
        /// The user's name in the header: how wide at most.
        account: f32,
        /// The band over a page with its name.
        band: f32,
        /// The card that explains the marks of the keys.
        legend: f32,
        /// The column of the keys before the shortcuts' names.
        chips: f32,
        /// The field a new shortcut is pressed in.
        keys_field: f32,
        /// A warning in the Edit shortcut popup: how tall at least.
        warning: f32,
        /// The Edit shortcut popup's outline.
        popup_line: Color,
        /// The list of the shortcut toolbar's tools: how wide.
        tools: f32,
        /// And how tall.
        tools_tall: f32,
        /// The fields under a list.
        editor: f32,
        /// The popup with the keys that can't be used.
        info: f32,
        /// From its sign to the popup.
        info_left: f32,
        /// How far the popup begins above its sign.
        info_up: f32,
        /// A key in it.
        info_cell: f32,
        /// The list of languages.
        language: f32,
        /// The outline of a list that can't be opened.
        off_line: Color,
        /// What is wrong with a name, under its field.
        invalid: Color,
        /// A note under a setting.
        note: Color,
        /// The outline of an export rule's field.
        rule_line: Color,
        /// The list of placeholders that fit: how tall at most.
        complete: f32,
        /// The chosen placeholder in it.
        complete_on: Color,
        /// A placeholder in an export rule.
        placeholder: Color,
        /// The column of a table's buttons.
        action: f32,
        /// The line under the head of the table of material libraries.
        head_line: Color,
        /// A column of the Add libraries dialog.
        library_cell: f32,
        /// The dialog's lists: how tall.
        library_body: f32,
        /// The list on its left.
        library_nav: f32,
        /// Its table: how tall at most.
        library_rows: f32,
        /// Its band with the buttons.
        library_foot: f32,
        /// The chosen library.
        library_on: Color,
        /// The ring of a choice that is off.
        radio_line: Color,
    }
}

tokens! {
    /// The panel over the view that sets up a print.
    PrintLook {
        /// The Print setup panel.
        width: f32,
        /// And how tall.
        tall: f32,
    }
}

tokens! {
    /// The release settings, the numbering schemes and the workflow.
    ReleaseLook {
        /// A watermark's name and its field in the settings.
        watermark: f32,
        /// A note under a setting: how wide at most.
        note: f32,
        /// The form of a new revision scheme.
        scheme: f32,
        /// Its list of revisions: how tall.
        scheme_preview: f32,
        /// The list of revision schemes.
        scheme_list: f32,
        /// The field of the suffix.
        suffix: f32,
        /// The part of a display name before its field.
        name_label: f32,
        /// The field of a display name's part.
        name_field: f32,
        /// A field of a custom property.
        property: f32,
        /// The columns of a revision table's template: how tall at least.
        columns: f32,
        /// The drawing that explains a numbering scheme.
        chart: f32,
        /// The word over its prefix.
        chart_prefix: f32,
        /// The word over its least length.
        chart_min: f32,
        /// The word over its next number.
        chart_next: f32,
        /// The column of the version graph beside the versions to pick from.
        version_cell: f32,
        /// The line in it.
        version_line: f32,
        /// From the column's edge to the line.
        version_line_left: f32,
        /// From a row's edge to the line's end at the first and the last version.
        version_line_end: f32,
        /// The picture beside a document that was found.
        found: f32,
        /// The bar beside the chosen page of the company's settings.
        nav_mark: f32,
        /// The line beside the pages and around a property's form.
        nav_line: Color,
        /// The option under the pointer in a numbering scheme's lists.
        option_on: Color,
        /// A custom property under the pointer.
        row_hover: Color,
        /// Under the cross that closes the workflow.
        close: Color,
        /// The names of a Part Studio's configuration inputs in Add items.
        config_name: f32,
        /// Their fields.
        config_field: f32,
        /// The arrow that opens a Part Studio in Add items, and the one of an item with drawings.
        arrow: f32,
        /// The room of an item's picture in Add items.
        studio_picture: f32,
        /// The list to pick from in Add items.
        picker: f32,
        /// How tall Add items' two lists are.
        picker_tall: f32,
        /// How tall a candidate's comments are.
        comments_tall: f32,
        /// Beside an item of the candidate.
        row_side: f32,
        /// Beside the drawing of an item.
        row_child: f32,
        /// An item's picture.
        picture: f32,
        /// An item's Revision field.
        revision: f32,
        /// The menu beside Reject.
        reject_menu: f32,
        /// An item picked in Add items.
        picked: Color,
        /// The chosen draft.
        chosen: Color,
        /// The chip of an approver or observer.
        person: Color,
        /// A row of the footer's menus under the pointer.
        menu_hover: Color,
        /// The text of the footer's menus.
        menu_text: Color,
        /// The corner of an item or field that is new in the candidate.
        new_mark: Color,
        /// The link in an item's band.
        link: Color,
        /// The ? beside the required fields.
        help: Color,
        /// The edge of an item's band that stops the release.
        danger_line: Color,
        /// The line between Reject and its arrow.
        reject_line: Color,
        /// Submit while it can't be clicked.
        submit_off: Color,
        /// Reject while it can't be clicked.
        reject_off: Color,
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
        /// Around the ring over the 3D view.
        pill_room: f32,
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
        /// The widest item whose tooltip stands under its middle; a wider one's stands by the pointer (0: all do).
        owner: f32,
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
        /// A small toggle that is on.
        picked: Color,
        /// Over what can't be used for the moment.
        veil: Color,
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
        /// The shade inside a button that is pressed in.
        sunken: Color,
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
        /// A sample of the text a sketch will hold.
        sample: Color,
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
        /// The "?" at the foot of a dialog or panel; the new look has one grey for all of them.
        help: Color,
        /// The same where Classic has a darker one.
        help_strong: Color,
        /// Where Classic has a lighter one.
        help_soft: Color,
        /// Where Classic has its lightest.
        help_faint: Color,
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
        /// Around the sample of a text.
        sample: Color,
    }
}

tokens! {
    Action {
        fill: Color,
        hover: Color,
        pressed: Color,
        text: Color,
        /// The card about an update: its main button under the pointer.
        hover_dark: Color,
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
        /// What the widget library counts its own steps from.
        library: f32,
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
        /// What the widget library rounds by itself.
        library: f32,
        /// Its larger corners.
        library_lg: f32,
        /// Small marks beside a name, 20 px and less: a custom feature's initials.
        mark: f32,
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
        /// The arrow's part of a split button in a table's cell.
        caret_sm: f32,
        /// The same beside a button of a panel.
        caret_md: f32,
        /// The same beside a page's button.
        caret_lg: f32,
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
        /// The picture of a tab in the card Ctrl+Tab opens, how wide.
        tab_width: f32,
        /// The picture of a tab in that card, how high.
        tab_height: f32,
        /// A part in a list of its configurations, a square.
        part: f32,
        /// The ring that marks a colour in the mixer's square.
        mark: Color,
        /// The frame that marks a hue in its strip.
        band: Color,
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
        /// The dot in a table's sign that shows its fixed corner.
        anchor_dot: f32,
        /// The ring at the end of the line where a dragged row lands.
        drop_end: f32,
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
        /// Under the tab in use of a dialog that is a page of its own.
        border_chosen: f32,
        /// The line through a colour that is off.
        border_crossed: f32,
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
        sketch_label: SketchLabel,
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
        /// Over a selected part, and over a selected surface.
        body: Color,
        /// Over a selected surface.
        surface: Color,
        /// The ring at the middle of the edge under the pointer.
        edge_middle: Color,
        /// A corner picked for a mate's dialog.
        mate_pick: Color,
        /// The edges of a part whose row is under the pointer.
        previewed_edge: Color,
        /// The same, behind other parts.
        previewed_hidden: Color,
        /// The edges of a lit part behind other parts.
        hidden: Color,
        /// The edges of a part's ghost.
        ghost_edge: Color,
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
        /// The triangles of a mesh.
        mesh: Color,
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
        /// One of a sketch that is only shown.
        shown: Color,
        /// The lines of a dimension of a shown sketch, under the pointer.
        shown_hover: Color,
        /// The box behind its value then.
        shown_box: Color,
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
        /// The move triad with its rings and squares.
        triad: Stroke,
        triad_hovered: Stroke,
        /// Transform's, with arrows and rings alone.
        transform: Stroke,
        transform_hovered: Stroke,
        /// A rotation's ring, and the lines from its axis.
        turn: Stroke,
        /// The two-headed one along an edge (a flange's length).
        tangent: Stroke,
        tangent_hovered: Stroke,
        tangent_dragged: Stroke,
        /// Those that move and turn a section.
        section: Stroke,
        section_hovered: Stroke,
        section_dragged: Stroke,
        /// The arrow of the direction a draft is pulled in.
        pull: Stroke,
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
        /// The inside of the points a mate connector can stand on.
        point_paper: Color,
        /// The dot of a selected origin.
        origin: Color,
        /// Its ring.
        origin_ring: Color,
        /// The dot of an origin picked for a mate's dialog.
        origin_picked: Color,
        /// Its ring.
        origin_picked_ring: Color,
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
        /// Behind the sign of a constraint in a drawing's sketch.
        sign: Color,
        /// The sign under the pointer.
        sign_hover: Color,
        /// The picked one.
        sign_selected: Color,
        /// One that can't hold.
        sign_error: Color,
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
        /// What two parts share.
        overlap: Color,
    }
}

tokens! {
    /// Two versions side by side: the bar over them, the list of what differs and compared code.
    ComparePage {
        /// The two names in Classic's bar.
        name: Color,
        /// The mark of a feature that differs.
        changed: Color,
        /// Of one that only the target has.
        added: Color,
        /// The edge of the dot on a tab without differences.
        dot_line: Color,
        /// The base's row in lists, and a chosen feature's.
        base_row: Color,
        /// The target's row.
        target_row: Color,
        /// The units under a side's name.
        units: Color,
        /// A value's text.
        value: Color,
        /// The scroll bars of compared code.
        thumb: Color,
        /// Behind the line numbers of compared code.
        code_gutter: Color,
        /// The hatching where the other side has lines.
        code_gap: Color,
        /// A line that is taken out.
        gone: Color,
        /// The bar before it.
        gone_bar: Color,
        /// The part of it that differs.
        gone_mark: Color,
        /// A line that is put in.
        new: Color,
        /// The bar before it.
        new_bar: Color,
        /// The part of it that differs.
        new_mark: Color,
        /// The sign on a merge strategy's card: its width, and half its height.
        strategy: f32,
        /// The tick at a change the merge keeps.
        kept: Color,
        /// The mark at a tab that goes with the merge.
        lost: Color,
        /// The sign that says why a tab can't be merged.
        why: Color,
        /// The frame of a merge's notice.
        notice_line: Color,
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
        /// The first workspace's line and dots.
        lane_1: Color,
        /// The second's; after the sixth they start again.
        lane_2: Color,
        /// The third's.
        lane_3: Color,
        /// The fourth's.
        lane_4: Color,
        /// The fifth's.
        lane_5: Color,
        /// The sixth's.
        lane_6: Color,
        /// The triangle of a release: half its width.
        release: f32,
        /// The line down from Start.
        stem: f32,
        /// The bar under it: half its width.
        foot: f32,
        /// The chosen row.
        row_on: Color,
        /// The row under the pointer.
        row_hover: Color,
        /// The badge of a release that waits to be approved.
        pending: Color,
        /// Of one that is out.
        released: Color,
        /// An item of a version's properties under the pointer.
        item_hover: Color,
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
        /// The parts while their overlap is shown.
        neutral: Color,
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
    /// The values and small signs a sketch shows in the view.
    SketchLabel {
        /// The line from a constraint's tile to what it belongs to.
        leader: Color,
        /// The ƒx before a value that is a variable.
        variable: Color,
        /// The ƒ before one that is an expression.
        expression: Color,
        /// Under a pattern's value at rest.
        rest: Color,
        /// A used curve's mark.
        used_hover: Color,
        used_selected: Color,
        /// The sign of the constraint a click would make, by the pointer.
        snap: Color,
        snap_ink: Color,
        /// The same for a point on a curve.
        badge: Color,
        /// The bar on both sides of its square.
        badge_line: Color,
        /// Its square.
        badge_edge: Color,
        /// In the middle of its square.
        badge_core: Color,
        /// Around the grip of a conic's slider.
        slider_edge: Color,
        /// A polygon's diameter.
        readout: Tile,
        /// A dimension's value, and a pattern's.
        hover: Tile,
        selected: Tile,
        conflict: Tile,
        /// Offset's distance under the pointer.
        offset: Tile,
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

tokens! {
    /// What only a drawing's panels and dialogs have.
    DrawingLook {
        /// Between the settings of a hatch.
        rule: Color,
        /// Over the foot of the line styles.
        row_rule: Color,
        /// Behind the foot of the line styles.
        foot: Color,
        /// Around the field that takes what is picked next.
        picks_line: Color,
        /// Behind the field that takes a table's views.
        picks_fill: Color,
        /// Behind a view that a callout names.
        picked: Color,
        /// The line under a panel's first field, and the sheets' own marks.
        focus: Color,
        /// The line under a field of the drawing's properties that is typed in.
        focus_line: Color,
        /// A link to what a view shows.
        link: Color,
        /// Behind a field whose value is gone.
        missing: Color,
        /// Behind a button that turns something round, when it has.
        turned: Color,
        /// The lines that follow the pointer while a view is placed.
        guide: Color,
        /// The cross where a view can't go.
        banned: Color,
        /// Around a panel's tool that is in use.
        tool_line: Color,
        /// Around a field of the table dialog.
        field_line: Color,
        /// A sheet's row that is selected.
        sheet_selected: Color,
        /// The same row under the pointer.
        sheet_selected_hover: Color,
        /// Any other row under the pointer.
        sheet_hover: Color,
        /// The rows of the sheet that is open.
        sheet_tinted: Color,
        /// Under each of these rows.
        sheet_line: Color,
        /// Behind a sheet's name beside the pointer.
        sheet_tip: Color,
        /// Beside the tree of sheets and under its tabs.
        tree_strip: Color,
        /// The edge of a panel towards the sheet.
        edge: Color,
        /// The button that takes a new name.
        rename_ok: Color,
        /// Behind selected text on the sheet.
        text_selected: Color,
        /// Behind a value in the text on the sheet.
        text_value: Color,
        /// What is typed on the sheet.
        text_ink: Color,
        /// Around text that is typed on the sheet.
        text_line: Color,
        /// Around an angle that is typed on the sheet.
        angle_line: Color,
        /// Behind the name of what a value on the sheet comes from.
        tip: Color,
        /// Typed into a field over the sheet.
        field_ink: Color,
        /// The drawing's own black, where a colour is picked.
        swatch_black: Color,
        /// Around the picture of a table's direction.
        tile_line: Color,
        /// Around the chosen one.
        tile_line_on: Color,
        /// Around the palette's search field that is typed in.
        search_focus: Color,
        /// The glow round that field.
        search_glow: Vec<ShadowLayer>,
        /// Around the palette's search field.
        search_line: Color,
        /// Behind the letters that a search found.
        found: Color,
        /// Behind a symbol's name.
        symbol_name: Color,
        /// Under the grip of the palette.
        grip_rule: Color,
        /// The sign of a value that fits.
        all_good: Color,
        /// The sign of one that doesn't.
        not_good: Color,
        /// A button that has nothing to do.
        go_off: Color,
        /// Behind a remark over a panel.
        remark: Color,
        /// Around that remark.
        remark_line: Color,
        /// Behind a small bar of tools, and beside a dialog's tab.
        bar: Color,
        /// Around an open list of lines.
        list_line: Color,
        /// Around the search of the Create Drawing dialog.
        chooser_focus: Color,
        /// The arrow of that dialog's list.
        caret: Color,
        /// The same when the list has the keys.
        caret_on: Color,
        /// Over the dialog's tab that is open.
        tab_top: Color,
        /// Behind a detail's shape that can't be changed, the chosen one.
        shape_on: Color,
        /// Around it.
        shape_on_line: Color,
        /// Behind the others.
        shape_off: Color,
        /// Around the others.
        shape_off_line: Color,
        /// A shape under the pointer.
        shape_hover: Color,
        /// The name of a tab that can't be opened.
        tab_off: Color,
        /// Under a label that is empty.
        invalid_line: Color,
        /// What is wrong with a datum target.
        invalid_text: Color,
        /// The small icons beside a datum target's settings.
        icon: Color,
        /// The ones that can't be used.
        icon_off: Color,
        /// Behind the button that turns a pattern round.
        toggle: Color,
        /// The same when it is turned.
        toggle_on: Color,
        /// The same when it can't be.
        toggle_off: Color,
        /// Over the names of a configuration's studio.
        pair_rule: Color,
        /// The hint in an empty tolerance field.
        hint: Color,
        /// Around the pictures of a thread.
        thread_line: Color,
        /// An arrowhead under the pointer.
        arrow_hover: Color,
        /// The arrow of the arrowheads' list.
        arrow_caret: Color,
        /// Behind the name of a group of properties.
        heading: Color,
        /// Between the tabs beside a panel.
        side_tab_line: Color,
        /// Behind these tabs.
        side_tab: Color,
        /// One of them under the pointer.
        side_tab_hover: Color,
        /// Around a picture that can be chosen.
        choice_line: Color,
        /// Around the chosen picture.
        choice_line_on: Color,
        /// The arrow of a list in the drawing's properties.
        list_caret: Color,
        /// Around a tool's help card.
        help_line: Color,
        /// Under its title.
        help_rule: Color,
        /// Behind a field of the inspection table.
        number_field: Color,
        /// Around a corner where a revision table can stand.
        anchor_line: Color,
        /// Behind the chosen one.
        anchor_on: Color,
        /// The table in it.
        anchor_dot: Color,
        /// Around the part of a note's ruler that the note takes, and its grips.
        ruler_line: Color,
        /// The marks of the ruler.
        ruler_tick: Color,
        /// Around its grips.
        ruler_grip: Color,
        /// Between the cells of the inspection items.
        grid_line: Color,
        /// An inspection item that is selected.
        row_on: Color,
        /// Behind the tool in use.
        tool_on: Color,
        /// Behind a number that can't be.
        invalid: Color,
        /// What an unreleased sheet says across itself.
        watermark: Color,
        /// The ground of an imported model space.
        model_space: Color,
        /// The same as other programs show it.
        model_space_dark: Color,
        /// The rows of a selected table on the sheet.
        table_rows: Color,
        /// Its header.
        table_header: Color,
        /// The row or column under the pointer.
        table_lit: Color,
        /// The arrow beside a tool of the drawing toolbar that opens its menu.
        tool_caret: Color,
    }
}

tokens! {
    /// What only a Part Studio's panels, dialogs and tools have.
    PartStudioLook {
        /// Round the list of features while they are worked out again.
        regen_line: Color,
        /// Behind the box of a configuration's value that is on or off.
        config_check: Color,
        /// The part's name over its configurations.
        config_name: Color,
        /// The row and the column of the inspected value under the pointer.
        inspected: Color,
        /// The chosen way to select in Create selection's list.
        criterion: Color,
        /// Its buttons under the pointer.
        criterion_button: Color,
        /// Behind a feature in the list of what depends on what.
        dependency: Color,
        /// Behind the tools the S key brings to the pointer.
        quick_fill: Color,
        /// The version a table is taken from.
        version_picked: Color,
        /// Behind the small picture of a part to insert.
        thumb: Color,
        /// The dot beside a context that has an update.
        stale: Color,
        /// The scroll bar under the table of bends.
        scroll_thumb: Color,
        /// Between a list of picks and what stands under it.
        field_rule: Color,
        /// CLEAR under a list of picks.
        clear: Color,
        /// A kind of tolerance that is shown.
        tolerance_on: Color,
        /// Around it.
        tolerance_on_line: Color,
        /// The box of an export's choice that can't be used.
        check_off: Color,
        /// Around it.
        check_off_line: Color,
        /// Around one that can.
        check_line: Color,
        /// Over an export's field that can't be used.
        field_veil: Color,
        /// A face of the assembly around the part that the feature uses.
        context_ref: Color,
        /// Around it.
        context_ref_line: Color,
        /// A selected face of the assembly around the part.
        context_selected: Color,
        /// Where a part stood that Transform moves.
        ghost: Color,
        /// A flattened surface.
        sheet: Color,
        /// Where flattening it presses it together.
        compression: Color,
        /// Where flattening it stretches it.
        tension: Color,
        /// The dark squares over a surface that show how it is stretched.
        checker_dark: Color,
        /// The light ones.
        checker_light: Color,
        /// Behind the word that marks a release in progress in a list of uses.
        in_progress: Color,
        /// The cut end of a part that Edit body shows open.
        cut_cap: Color,
        /// A selected bend in the flat view.
        flat_bend: Color,
        /// Under the head of the lists of custom tables.
        custom_line: Color,
    }
}

tokens! {
    /// What only an assembly's panels have.
    AssemblyLook {
        /// Behind a part number beside a name.
        number: Color,
        /// Behind the small cross that empties a field.
        clear: Color,
        /// Behind a value beside the pointer.
        value_tag: Color,
        /// Behind every second row of a list.
        stripe: Color,
        /// The outline of what a mate's limits reach.
        manipulator: Color,
        /// The dot in a small box of the flyout that is on.
        dot: Color,
        /// Behind the button that finds a fastener's size, when on.
        auto_size: Color,
        /// The arrows of the fasteners' scrollbar.
        scroll_arrow: Color,
        /// Its thumb.
        scroll_thumb: Color,
        /// The name of a hidden mate that failed.
        failed_hidden: Color,
        /// Behind a row that belongs to what is hovered.
        related: Color,
        /// X beside a centre of mass.
        axis_x: Color,
        /// Y beside it.
        axis_y: Color,
        /// Z beside it.
        axis_z: Color,
    }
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
