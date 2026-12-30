use bevy::{
    input::{
        ButtonState,
        keyboard::KeyboardInput,
        mouse::{MouseScrollUnit, MouseWheel},
    },
    prelude::*,
};
use clap::Parser;
use slofox::{
    config::{MouthMode, Options},
    signs::StudioSigns,
};

use super::Session;

#[derive(Resource, Default)]
pub(crate) struct Menu {
    pub(crate) open: bool,
    pub(crate) recording_open: bool,
    editing: Option<(Field, String)>,
    focused: Option<Field>,
    replace_on_input: bool,
    error: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Component)]
pub(crate) enum Field {
    Subtitle,
    Date,
    Time,
    ChatGain,
    MicGain,
    Threshold,
    MicThreshold,
    ChatDelay,
    MicDelay,
    ChatFormants,
    MicFormants,
    AudioDiagnostics,
    Fps,
    MouthMode,
    Portrait,
    StudioLayout,
    ShortsGap,
    DemoScreen,
    LiveWindow,
    Christmas,
    Cartoon,
    ArtCartoon,
    Diagnostics,
}

impl Field {
    const ALL: [Self; 23] = [
        Self::Subtitle,
        Self::Date,
        Self::Time,
        Self::StudioLayout,
        Self::ShortsGap,
        Self::DemoScreen,
        Self::LiveWindow,
        Self::Christmas,
        Self::Cartoon,
        Self::ArtCartoon,
        Self::ChatGain,
        Self::MicGain,
        Self::Threshold,
        Self::MicThreshold,
        Self::ChatDelay,
        Self::MicDelay,
        Self::ChatFormants,
        Self::MicFormants,
        Self::AudioDiagnostics,
        Self::Fps,
        Self::MouthMode,
        Self::Portrait,
        Self::Diagnostics,
    ];
    fn visible(self, shorts: bool) -> bool {
        if shorts {
            !matches!(
                self,
                Self::Cartoon | Self::ArtCartoon | Self::Christmas | Self::Portrait
            )
        } else {
            self != Self::ShortsGap
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Subtitle => "Studio subtitle",
            Self::Date => "Studio date (YYYY-MM-DD)",
            Self::Time => "Studio time (HH:MM local)",
            Self::ChatGain => "Jati / ChatGPT gain",
            Self::MicGain => "Oli / microphone gain",
            Self::Threshold => "Jati / base noise threshold (RMS)",
            Self::MicThreshold => "Oli threshold (blank = auto)",
            Self::ChatDelay => "Jati mouth delay (ms)",
            Self::MicDelay => "Oli mouth delay (ms)",
            Self::ChatFormants => "Jati formant scale (next Prepare)",
            Self::MicFormants => "Oli formant scale (next Prepare)",
            Self::AudioDiagnostics => "Terminal diagnostics (next Prepare)",
            Self::Fps => "Frame rate target (fps)",
            Self::MouthMode => "Mouth animation",
            Self::Portrait => "Portrait framing",
            Self::StudioLayout => "Studio layout (F4)",
            Self::ShortsGap => "Shorts host gap (0-0.30)",
            Self::DemoScreen => "Demo monitor image (PNG path)",
            Self::LiveWindow => "Demo live window",
            Self::Christmas => "Christmas decorations",
            Self::Cartoon => "Cartoon 3D model (prototype)",
            Self::ArtCartoon => "Cartoon artwork (2.5D)",
            Self::Diagnostics => "Diagnostic overlay",
        }
    }
    fn flag(self) -> Option<&'static str> {
        Some(match self {
            Self::Subtitle => "--subtitle",
            Self::DemoScreen => "--demo-screen",
            Self::ShortsGap => "--shorts-gap",
            Self::Date => "--calendar-date",
            Self::Time => "--calendar-time",
            Self::ChatGain => "--browser-gain",
            Self::MicGain => "--microphone-gain",
            Self::Threshold => "--threshold",
            Self::MicThreshold => "--microphone-threshold",
            Self::ChatDelay => "--browser-delay-ms",
            Self::MicDelay => "--microphone-delay-ms",
            Self::ChatFormants => "--browser-formant-scale",
            Self::MicFormants => "--microphone-formant-scale",
            Self::Fps => "--fps",
            _ => return None,
        })
    }
    fn value(self, session: &Session) -> String {
        let options = &session.options;
        match self {
            Self::Subtitle => options.subtitle.clone(),
            Self::LiveWindow => session.live_window.label(),
            Self::DemoScreen => options
                .demo_screen
                .as_ref()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
            Self::Date => options
                .calendar_date
                .map(|d| d.to_string())
                .unwrap_or_default(),
            Self::Time => options
                .calendar_time
                .map(|t| t.format("%H:%M").to_string())
                .unwrap_or_default(),
            Self::ChatGain => options.browser_gain.to_string(),
            Self::MicGain => options.microphone_gain.to_string(),
            Self::Threshold => options.threshold.to_string(),
            Self::MicThreshold => options
                .microphone_threshold
                .map(|v| v.to_string())
                .unwrap_or_default(),
            Self::ChatDelay => options.browser_delay_ms.to_string(),
            Self::MicDelay => options.microphone_delay_ms.to_string(),
            Self::ChatFormants => options.browser_formant_scale.to_string(),
            Self::MicFormants => options.microphone_formant_scale.to_string(),
            Self::AudioDiagnostics => on_off(options.audio_diagnostics),
            Self::Fps => options.fps.to_string(),
            Self::MouthMode => match options.mouth_mode {
                MouthMode::Formants => "Formants",
                MouthMode::Volume => "Volume",
            }
            .into(),
            Self::Portrait => on_off(options.portrait_preview),
            Self::StudioLayout => session.layout_label().into(),
            Self::ShortsGap => options.shorts_gap.to_string(),
            Self::Christmas => on_off(options.christmas),
            Self::Cartoon => match session.cartoon_status {
                crate::studio::cartoon::Status::Unavailable => "Models not installed".into(),
                crate::studio::cartoon::Status::Loading => "Loading models…".into(),
                crate::studio::cartoon::Status::Invalid => "Model error; classic".into(),
                crate::studio::cartoon::Status::Ready => on_off(options.cartoon_avatars),
            },
            Self::ArtCartoon => match session.art_status {
                crate::studio::cartoon::Status::Unavailable => "Artwork not installed".into(),
                crate::studio::cartoon::Status::Loading => "Loading artwork…".into(),
                crate::studio::cartoon::Status::Invalid => "Artwork error; classic".into(),
                crate::studio::cartoon::Status::Ready => on_off(options.cartoon_art),
            },
            Self::Diagnostics => on_off(session.overlay),
        }
    }
    fn parse(self, value: &str) -> Result<Options, String> {
        let flag = self.flag().ok_or("Not a text setting")?;
        if matches!(
            self,
            Self::Date | Self::Time | Self::MicThreshold | Self::DemoScreen
        ) && value.trim().is_empty()
        {
            return Ok(Options::parse_from(["slofox"]));
        }
        let value = if self == Self::Subtitle {
            value
        } else {
            value.trim()
        };
        // Use the exact same parsers and bounds as the CLI (including finite floats).
        Options::try_parse_from(["slofox", &format!("{flag}={value}")]).map_err(|error| {
            error
                .to_string()
                .lines()
                .next()
                .unwrap_or("Invalid value")
                .to_string()
        })
    }
    fn apply(
        self,
        session: &mut Session,
        signs: &mut StudioSigns,
        value: &str,
    ) -> Result<(), String> {
        let parsed = self.parse(value)?;
        let options = &mut session.options;
        match self {
            Self::Subtitle => {
                options.subtitle = parsed.subtitle;
                signs.subtitle = options.subtitle.clone();
            }
            Self::Date => {
                let mut candidate = signs.clone();
                candidate.date = parsed
                    .calendar_date
                    .unwrap_or_else(|| StudioSigns::default().date);
                candidate.utc_datetime()?;
                options.calendar_date = parsed.calendar_date;
                signs.date = candidate.date;
            }
            Self::Time => {
                let mut candidate = signs.clone();
                candidate.time = parsed
                    .calendar_time
                    .unwrap_or_else(|| StudioSigns::default().time);
                candidate.utc_datetime()?;
                options.calendar_time = parsed.calendar_time;
                signs.time = candidate.time;
            }
            Self::DemoScreen => {
                if let Some(path) = &parsed.demo_screen {
                    crate::studio::demo_set::read_screen(path)?;
                }
                if options.demo_screen != parsed.demo_screen {
                    options.demo_screen = parsed.demo_screen;
                    session.live_window.stop();
                }
            }
            Self::ShortsGap => options.shorts_gap = parsed.shorts_gap,
            Self::ChatGain => options.browser_gain = parsed.browser_gain,
            Self::MicGain => options.microphone_gain = parsed.microphone_gain,
            Self::Threshold => options.threshold = parsed.threshold,
            Self::MicThreshold => options.microphone_threshold = parsed.microphone_threshold,
            Self::ChatDelay => {
                options.browser_delay_ms = parsed.browser_delay_ms;
                if let Some(reader) = session.readers.get_mut(0) {
                    reader.set_delay_ms(options.browser_delay_ms);
                }
            }
            Self::MicDelay => {
                options.microphone_delay_ms = parsed.microphone_delay_ms;
                if let Some(reader) = session.readers.get_mut(1) {
                    reader.set_delay_ms(options.microphone_delay_ms);
                }
            }
            Self::Fps => options.fps = parsed.fps,
            Self::ChatFormants => options.browser_formant_scale = parsed.browser_formant_scale,
            Self::MicFormants => options.microphone_formant_scale = parsed.microphone_formant_scale,
            _ => unreachable!(),
        }
        Ok(())
    }
    fn toggle(self, session: &mut Session) {
        match self {
            Self::MouthMode => {
                session.options.mouth_mode = match session.options.mouth_mode {
                    MouthMode::Formants => MouthMode::Volume,
                    MouthMode::Volume => MouthMode::Formants,
                }
            }
            Self::Portrait => session.options.portrait_preview = !session.options.portrait_preview,
            Self::StudioLayout => session.toggle_layout(),
            Self::LiveWindow => {
                if !session.options.demo_setup_preview {
                    session.live_window.toggle();
                }
            }
            Self::Christmas => session.options.christmas = !session.options.christmas,
            Self::Cartoon => {
                if session.options.shorts || session.layout.progress() > 0.0 {
                    return;
                }
                if session.cartoon_status == crate::studio::cartoon::Status::Ready {
                    session.options.cartoon_avatars = !session.options.cartoon_avatars;
                    if session.options.cartoon_avatars {
                        session.options.cartoon_art = false;
                    }
                }
            }
            Self::ArtCartoon => {
                if session.options.shorts || session.layout.progress() > 0.0 {
                    return;
                }
                if session.art_status == crate::studio::cartoon::Status::Ready {
                    session.options.cartoon_art = !session.options.cartoon_art;
                    if session.options.cartoon_art {
                        session.options.cartoon_avatars = false;
                    }
                }
            }
            Self::Diagnostics => session.overlay = !session.overlay,
            Self::AudioDiagnostics => {
                session.options.audio_diagnostics = !session.options.audio_diagnostics
            }
            _ => {}
        }
    }
}

fn on_off(value: bool) -> String {
    if value { "On" } else { "Off" }.into()
}

#[derive(Component)]
pub(crate) struct Panel;
#[derive(Component)]
pub(crate) struct MenuBody;
#[derive(Component)]
pub(crate) struct ValueLabel(Field);
#[derive(Component)]
pub(crate) struct Status;
#[derive(Component)]
pub(crate) struct Close;
#[derive(Component)]
pub(crate) struct Save;
#[derive(Component)]
pub(crate) struct SaveTuning;
#[derive(Component)]
pub(crate) struct OpenRecording;

fn button_style() -> Node {
    Node {
        padding: UiRect::axes(px(10), px(4)),
        align_items: AlignItems::Center,
        ..default()
    }
}
fn text_label(value: &str, size: f32) -> impl Bundle {
    (
        Text::new(value),
        TextFont::from_font_size(size),
        TextColor(Color::srgb_u8(231, 238, 242)),
    )
}

pub(crate) fn setup(mut commands: Commands, session: Res<Session>) {
    let shorts = session.options.shorts;
    let narrow = shorts && session.options.shorts_width <= 420;
    use crate::window_size::PortraitHeight;
    let height = |classic| if shorts { Val::Auto } else { px(classic) };
    let min_height = |shorts_size| if shorts { px(shorts_size) } else { Val::Auto };
    let fs = |classic: f32| {
        if shorts {
            (classic - 2.0).max(12.0)
        } else {
            classic
        }
    };
    let wrap = || {
        TextLayout::linebreak(if shorts {
            bevy::text::LineBreak::WordOrCharacter
        } else {
            bevy::text::LineBreak::WordBoundary
        })
    };
    commands.spawn((
        Panel, GlobalZIndex(10),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: px(0), bottom: px(0), left: px(0), right: px(0),
            align_items: AlignItems::Center, justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.01, 0.02, 0.03, 0.88)),
    )).with_children(|root| {
        root.spawn((
            MenuBody,
            Node {
                width: px(840), max_width: percent(96), max_height: percent(96), overflow: Overflow::scroll_y(), padding: UiRect::all(px(14)),
                flex_direction: FlexDirection::Column, row_gap: px(2),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(30, 45, 59)),
        )).with_children(|panel| {
            panel.spawn((text_label("SLOFOX SETTINGS", fs(23.0)), wrap(), Node { height: height(32), min_height: min_height(30), flex_shrink: 0.0, ..default() }));
            panel.spawn((text_label("Click or use Tab. Enter applies/toggles; Escape cancels; wheel scrolls.", fs(13.0)), wrap(), PortraitHeight::height(34.0, 38.0), Node { height: if shorts { px(if narrow { 38 } else { 34 }) } else { px(24) }, flex_shrink: 0.0, ..default() }));
            for field in Field::ALL.into_iter().filter(|f| f.visible(session.options.shorts)) {
                // In a narrow portrait, reserve enough height for wrapped
                // labels and paths. A fixed Classic-height row cannot
                // contain a three-line label; the menu already scrolls.
                let (wide_height, narrow_height) = if matches!(field, Field::Subtitle | Field::DemoScreen | Field::LiveWindow) { (70.0, 112.0) } else { (38.0, 54.0) };
                let row_height = if !shorts { 28.0 } else if narrow { narrow_height } else { wide_height };
                panel.spawn((PortraitHeight::height(wide_height, narrow_height), Node {
                    display: Display::Flex, height: px(row_height), flex_shrink: 0.0,
                    align_items: AlignItems::Center, column_gap: px(8),
                    ..default()
                })).with_children(|row| {
                    row.spawn((text_label(field.label(), fs(15.0)), wrap(), Node { width: percent(if shorts { 43 } else { 40 }), height: if shorts { Val::Auto } else { px(23) }, min_height: min_height(23), flex_shrink: 0.0, ..default() }));
                    row.spawn((field, Button, PortraitHeight::height(wide_height-4.0, narrow_height-4.0), Node {
                        flex_grow: 1.0, min_width: px(0), height: if shorts { px(row_height-4.0) } else { px(24) },
                        ..button_style()
                    }, BackgroundColor(Color::srgb_u8(48, 69, 86)))).with_children(|button| {
                        if shorts {
                            button.spawn((ValueLabel(field), text_label("", fs(15.0)), wrap(), Node { width: percent(100), min_width: px(0), flex_shrink: 1.0, ..default() }));
                        } else {
                            button.spawn((ValueLabel(field), text_label("", 15.0)));
                        }
                    });
                });
            }
            panel.spawn((Status, text_label("", fs(13.0)), wrap(), PortraitHeight::height(36.0, 54.0), Node { height: if shorts { px(if narrow { 54 } else { 36 }) } else { px(23) }, flex_shrink: 0.0, ..default() }));
            panel.spawn((text_label("Formant scales and terminal diagnostics apply on the next Prepare. F3 opens recording setup.", fs(13.0)), wrap(), PortraitHeight::height(42.0, 60.0), Node { height: if shorts { px(if narrow { 60 } else { 42 }) } else { px(24) }, flex_shrink: 0.0, ..default() }));
            panel.spawn(Node { column_gap: px(10), row_gap: if shorts { px(6) } else { px(0) }, height: height(32), min_height: min_height(32), flex_wrap: if shorts { FlexWrap::Wrap } else { FlexWrap::NoWrap }, flex_shrink: 0.0, ..default() }).with_children(|row| {
                row.spawn((Save, Button, button_style(), BackgroundColor(Color::srgb_u8(38, 101, 84)))).with_children(|b| { b.spawn(text_label("Apply edit", fs(15.0))); });
                row.spawn((SaveTuning, Button, button_style(), BackgroundColor(Color::srgb_u8(48, 69, 86)))).with_children(|b| { b.spawn(text_label("Save tuning", fs(15.0))); });
                row.spawn((OpenRecording, Button, button_style(), BackgroundColor(Color::srgb_u8(48, 69, 86)))).with_children(|b| { b.spawn(text_label("Recording setup (F3)", fs(15.0))); });
                row.spawn((Close, Button, button_style(), BackgroundColor(Color::srgb_u8(48, 69, 86)))).with_children(|b| { b.spawn(text_label("Close settings (F2)", fs(15.0))); });
            });
        });
    });
}

fn apply_edit(menu: &mut Menu, session: &mut Session, signs: &mut ResMut<StudioSigns>) -> bool {
    if let Some((field, value)) = menu.editing.as_ref() {
        // Avoid regenerating sign textures for unrelated edits.
        let mut candidate = (**signs).clone();
        match field.apply(session, &mut candidate, value) {
            Ok(()) => {
                if matches!(field, Field::Subtitle | Field::Date | Field::Time) {
                    **signs = candidate;
                }
                menu.editing = None;
                menu.error.clear();
                true
            }
            Err(error) => {
                menu.error = error;
                false
            }
        }
    } else {
        true
    }
}

type MenuButtons<'w, 's> = Query<
    'w,
    's,
    (
        &'static Interaction,
        Option<&'static Field>,
        Option<&'static Close>,
        Option<&'static Save>,
        Option<&'static SaveTuning>,
        Option<&'static OpenRecording>,
    ),
    (Changed<Interaction>, With<Button>),
>;

pub(crate) fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    mut keyboards: MessageReader<KeyboardInput>,
    buttons: MenuButtons,
    mut menu: ResMut<Menu>,
    mut session: ResMut<Session>,
    mut signs: ResMut<StudioSigns>,
) {
    if keys.just_pressed(KeyCode::F3) {
        menu.recording_open = !menu.recording_open;
        menu.open = false;
        menu.editing = None;
        menu.focused = None;
        menu.error.clear();
        keyboards.clear();
        return;
    }
    if menu.recording_open && keys.just_pressed(KeyCode::Escape) {
        menu.recording_open = false;
        keyboards.clear();
        return;
    }
    if keys.just_pressed(KeyCode::F2) {
        menu.recording_open = false;
        menu.open = !menu.open;
        menu.editing = None;
        menu.focused = None;
        menu.error.clear();
        keyboards.clear();
        return;
    }
    if !menu.open {
        keyboards.clear();
        return;
    }
    for (interaction, field, close, save, save_tuning, open_recording) in &buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        if open_recording.is_some() {
            if apply_edit(&mut menu, &mut session, &mut signs) {
                menu.open = false;
                menu.recording_open = true;
            }
            continue;
        }
        if save_tuning.is_some() {
            if apply_edit(&mut menu, &mut session, &mut signs) {
                menu.error = crate::tuning::save(&session.options, false, session.overlay)
                    .map_or_else(
                        |e| e,
                        |_| "Tuning saved locally (no titles or devices).".into(),
                    );
            }
            continue;
        }
        if close.is_some() {
            menu.open = false;
            menu.editing = None;
            menu.error.clear();
            return;
        }
        if save.is_some() {
            apply_edit(&mut menu, &mut session, &mut signs);
            continue;
        }
        if let Some(field) = field {
            if menu
                .editing
                .as_ref()
                .is_some_and(|(active, _)| active == field)
            {
                continue;
            }
            if !apply_edit(&mut menu, &mut session, &mut signs) {
                continue;
            }
            menu.focused = Some(*field);
            if field.flag().is_some() {
                menu.editing = Some((*field, field.value(&session)));
                menu.replace_on_input = true;
            } else {
                field.toggle(&mut session);
            }
        }
    }
    for input in keyboards.read() {
        if input.state != ButtonState::Pressed {
            continue;
        }
        match input.key_code {
            KeyCode::Escape => {
                if menu.editing.take().is_none() {
                    menu.open = false;
                }
                menu.error.clear();
            }
            KeyCode::Tab => {
                if !apply_edit(&mut menu, &mut session, &mut signs) {
                    continue;
                }
                let reverse = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
                let fields: Vec<_> = Field::ALL
                    .into_iter()
                    .filter(|f| f.visible(session.options.shorts))
                    .collect();
                let position = menu
                    .focused
                    .and_then(|field| fields.iter().position(|f| *f == field));
                let next = match (position, reverse) {
                    (None, false) => 0,
                    (None, true) => fields.len() - 1,
                    (Some(i), false) => (i + 1) % fields.len(),
                    (Some(i), true) => (i + fields.len() - 1) % fields.len(),
                };
                let field = fields[next];
                menu.focused = Some(field);
                if field.flag().is_some() {
                    menu.editing = Some((field, field.value(&session)));
                    menu.replace_on_input = true;
                }
            }
            KeyCode::Enter | KeyCode::NumpadEnter => {
                if menu.editing.is_some() {
                    apply_edit(&mut menu, &mut session, &mut signs);
                } else if let Some(field) = menu.focused {
                    if field.flag().is_some() {
                        menu.editing = Some((field, field.value(&session)));
                        menu.replace_on_input = true;
                    } else {
                        field.toggle(&mut session);
                    }
                }
            }
            KeyCode::KeyA if keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) => {
                menu.replace_on_input = true;
            }
            KeyCode::Backspace => {
                let replace = menu.replace_on_input;
                if let Some((_, value)) = &mut menu.editing {
                    if replace {
                        value.clear();
                    } else {
                        value.pop();
                    }
                }
                menu.replace_on_input = false;
            }
            _ => {
                if keys.any_pressed([
                    KeyCode::ControlLeft,
                    KeyCode::ControlRight,
                    KeyCode::SuperLeft,
                    KeyCode::SuperRight,
                ]) {
                    continue;
                }
                if let Some(text) = &input.text {
                    let replace = menu.replace_on_input;
                    if let Some((_, value)) = &mut menu.editing {
                        if replace {
                            value.clear();
                        }
                        value.extend(
                            text.chars()
                                .filter(|c| !c.is_control())
                                .take(2000_usize.saturating_sub(value.chars().count())),
                        );
                        menu.replace_on_input = false;
                    }
                }
            }
        }
    }
}

/// Keep the final action buttons reachable even when the studio window is small.
pub(crate) fn scroll_menu(
    menu: Res<Menu>,
    mut wheel: MessageReader<MouseWheel>,
    mut panels: Query<(&mut ScrollPosition, &ComputedNode), With<MenuBody>>,
) {
    let delta: f32 = wheel
        .read()
        .map(|event| {
            -event.y
                * if event.unit == MouseScrollUnit::Line {
                    36.0
                } else {
                    1.0
                }
        })
        .sum();
    for (mut position, node) in &mut panels {
        let max = ((node.content_size().y - node.size().y) * node.inverse_scale_factor()).max(0.0);
        let y = if menu.open {
            (position.y + delta).clamp(0.0, max)
        } else {
            0.0
        };
        if position.y != y {
            position.y = y;
        }
    }
}

pub(crate) fn refresh(
    menu: Res<Menu>,
    session: Res<Session>,
    signs: Res<StudioSigns>,
    mut panels: Query<&mut Node, With<Panel>>,
    mut labels: Query<(&ValueLabel, &mut Text), Without<Status>>,
    mut statuses: Query<&mut Text, With<Status>>,
    mut button_colors: Query<(&Field, &Interaction, &mut BackgroundColor)>,
) {
    let display = if menu.open {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut panels {
        if node.display != display {
            node.display = display;
        }
    }
    if !menu.open {
        return;
    }
    for (field, interaction, mut color) in &mut button_colors {
        let next = Color::srgb_u8(48, 69, 86);
        let next = if menu.focused == Some(*field) {
            Color::srgb_u8(48, 104, 119)
        } else if *interaction == Interaction::Hovered {
            Color::srgb_u8(65, 87, 105)
        } else {
            next
        };
        if color.0 != next {
            color.0 = next;
        }
    }
    for (label, mut text) in &mut labels {
        let value = if let Some((field, value)) = &menu.editing
            && *field == label.0
        {
            format!(
                "{}  {}",
                if menu.replace_on_input {
                    "[replace]"
                } else {
                    ">"
                },
                value
            )
        } else {
            let value = label.0.value(&session);
            if label.0 == Field::Date && value.is_empty() {
                format!("{} (automatic)", signs.date)
            } else if label.0 == Field::Time && value.is_empty() {
                format!("{} (automatic)", signs.time.format("%H:%M"))
            } else if value.is_empty() {
                "(empty)".into()
            } else {
                value
            }
        };
        let mut value = compact(&value, 54);
        if session.options.shorts {
            // The bundled monospace font may not contain the ellipsis glyph.
            value = value.replace('…', "...");
        }
        if text.0 != value {
            text.0 = value;
        }
    }
    for mut text in &mut statuses {
        let message = if !menu.error.is_empty() {
            menu.error.as_str()
        } else if menu.editing.is_some() {
            "Enter or Apply edit commits this value; Esc cancels."
        } else {
            "Changes affect this session; close settings before recording."
        };
        if text.0 != message {
            text.0 = message.to_owned();
        }
    }
}

fn compact(value: &str, max_chars: usize) -> String {
    if value.chars().count() > max_chars {
        let suffix: String = value
            .chars()
            .rev()
            .take(max_chars - 1)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        format!("…{suffix}")
    } else {
        value.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_uses_cli_validation_and_accepts_blank_date() {
        for (f, bad) in [
            (Field::Fps, "0"),
            (Field::Threshold, "NaN"),
            (Field::ChatGain, "-1"),
            (Field::MicDelay, "2001"),
            (Field::Date, "2026-02-29"),
        ] {
            assert!(f.parse(bad).is_err());
        }
        assert_eq!(Field::Fps.parse("120").unwrap().fps, 120);
        assert!(Field::Date.parse("").unwrap().calendar_date.is_none());
        assert!(Field::Time.parse("").unwrap().calendar_time.is_none());
        assert_eq!(
            Field::Time
                .parse("00:00")
                .unwrap()
                .calendar_time
                .unwrap()
                .format("%H:%M")
                .to_string(),
            "00:00"
        );
        assert!(Field::Time.parse("24:00").is_err());
        assert_eq!(Field::Subtitle.parse("--test").unwrap().subtitle, "--test");
        assert_eq!(Field::Subtitle.parse("").unwrap().subtitle, "");
    }

    fn demo_session() -> Session {
        Session {
            options: Options::parse_from([
                "slofox",
                "--demo",
                "--clean",
                "--classic-avatars",
                "--browser-gain",
                "12",
            ]),
            live_window: Default::default(),
            shorts_director: Default::default(),
            layout: Default::default(),
            readers: Vec::new(),
            envelopes: Default::default(),
            poses: Default::default(),
            levels: [0.0; 2],
            statuses: Default::default(),
            started: std::time::Instant::now(),
            overlay: false,
            screenshot_taken: false,
            managed_chat_ready: false,
            active_formant_scales: [1.0; 2],
            cartoon_status: Default::default(),
            art_status: Default::default(),
        }
    }

    #[test]
    fn applying_time_in_menu_updates_studio_timestamp_not_just_options() {
        let date = chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        let initial_time = chrono::NaiveTime::from_hms_opt(13, 0, 0).unwrap();
        let mut app = App::new();
        app.insert_resource(demo_session())
            .insert_resource(StudioSigns {
                date,
                time: initial_time,
                ..default()
            })
            .insert_resource(Menu {
                editing: Some((Field::Time, "00:00".into())),
                ..default()
            })
            .add_systems(
                Update,
                |mut menu: ResMut<Menu>,
                 mut session: ResMut<Session>,
                 mut signs: ResMut<StudioSigns>| {
                    apply_edit(&mut menu, &mut session, &mut signs);
                },
            );
        app.update();
        let signs = app.world().resource::<StudioSigns>();
        assert_eq!(signs.date, date);
        assert_eq!(signs.time.format("%H:%M").to_string(), "00:00");
        assert_eq!(
            app.world().resource::<Session>().options.calendar_time,
            Some(signs.time)
        );
        assert!(app.world().resource::<Menu>().error.is_empty());
        app.world_mut().resource_mut::<Menu>().editing = Some((Field::Time, "24:00".into()));
        app.update();
        assert_eq!(
            app.world()
                .resource::<StudioSigns>()
                .time
                .format("%H:%M")
                .to_string(),
            "00:00"
        );
        assert!(!app.world().resource::<Menu>().error.is_empty());
    }

    #[test]
    fn layout_shortcut_works_with_open_menus_and_records_pending_request() {
        use crate::studio::cartoon::Status;
        use slofox::config::StudioLayout;
        let mut session = demo_session();
        session.options = Options::parse_from(["slofox", "--demo"]);
        session.art_status = Status::Loading;
        let mut app = App::new();
        app.insert_resource(session)
            .init_resource::<Menu>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, crate::controls);
        app.world_mut().resource_mut::<Menu>().open = true;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F4);
        app.update();
        assert_eq!(
            app.world().resource::<Session>().options.studio_layout,
            StudioLayout::Demo
        );
        assert_eq!(
            app.world().resource::<Session>().layout_label(),
            "Demo (waiting for artwork)"
        );
        app.world_mut().resource_mut::<Menu>().open = false;
        app.world_mut().resource_mut::<Menu>().recording_open = true;
        app.world_mut().resource_mut::<Session>().art_status = Status::Ready;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F4);
        app.update();
        assert_eq!(
            app.world().resource::<Session>().options.studio_layout,
            StudioLayout::Talk
        );
        app.world_mut().resource_mut::<Menu>().recording_open = false;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);
        app.update();
        assert_eq!(
            app.world().resource::<Session>().options.studio_layout,
            StudioLayout::Demo
        );
        // F2 provides the same action, independent of keyboard mapping.
        Field::StudioLayout.toggle(&mut app.world_mut().resource_mut::<Session>());
        assert_eq!(
            app.world().resource::<Session>().options.studio_layout,
            StudioLayout::Talk
        );
    }

    #[test]
    fn tonic_shortcuts_are_shorts_only_and_respect_text_entry() {
        let mut session = demo_session();
        session.options = Options::parse_from(["slofox", "--shorts", "--demo"]);
        let mut app = App::new();
        app.insert_resource(session)
            .init_resource::<Menu>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, crate::controls);
        for (key, menu_open, shorts, expected) in [
            (KeyCode::KeyT, false, true, true),
            (KeyCode::KeyT, true, true, true),
            (KeyCode::F7, true, true, false),
            (KeyCode::F7, false, false, false),
            (KeyCode::KeyT, false, false, false),
            (KeyCode::F7, false, true, true),
            (KeyCode::F7, false, true, false),
        ] {
            app.world_mut().resource_mut::<Menu>().open = menu_open;
            app.world_mut().resource_mut::<Session>().options.shorts = shorts;
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(key);
            app.update();
            assert_eq!(
                app.world().resource::<Session>().options.shorts_drinks,
                expected
            );
        }
        assert!(Options::try_parse_from(["slofox", "--shorts-drinks"]).is_err());
        assert!(Options::parse_from(["slofox", "--shorts", "--shorts-drinks"]).shorts_drinks);
    }

    #[test]
    fn cartoon_mode_requires_both_models_ready() {
        let mut session = demo_session();
        Field::Cartoon.toggle(&mut session);
        assert!(!session.options.cartoon_avatars);
        session.cartoon_status = crate::studio::cartoon::Status::Ready;
        Field::Cartoon.toggle(&mut session);
        assert!(session.options.cartoon_avatars);
        Field::Cartoon.toggle(&mut session);
        assert!(!session.options.cartoon_avatars);
        Field::ArtCartoon.toggle(&mut session);
        assert!(!session.options.cartoon_art);
        session.art_status = crate::studio::cartoon::Status::Ready;
        Field::ArtCartoon.toggle(&mut session);
        assert!(session.options.cartoon_art);
        Field::Cartoon.toggle(&mut session);
        assert!(session.options.cartoon_avatars);
        assert!(!session.options.cartoon_art);
    }

    #[test]
    fn menu_systems_open_apply_and_close_without_enabling_demo_capture() {
        let mut app = App::new();
        app.insert_resource(demo_session())
            .init_resource::<Menu>()
            .init_resource::<StudioSigns>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<KeyboardInput>()
            .add_systems(Startup, setup)
            .add_systems(Update, (interact, refresh).chain());
        app.update();
        assert!(!app.world().resource::<Menu>().open);
        let panel = app
            .world_mut()
            .query_filtered::<Entity, With<Panel>>()
            .single(app.world())
            .unwrap();
        assert_eq!(
            app.world().get::<Node>(panel).unwrap().display,
            Display::None
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F2);
        app.update();
        assert!(app.world().resource::<Menu>().open);
        assert_eq!(
            app.world().get::<Node>(panel).unwrap().display,
            Display::Flex
        );
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        let gain = app
            .world_mut()
            .query::<(Entity, &Field)>()
            .iter(app.world())
            .find(|(_, f)| **f == Field::ChatGain)
            .unwrap()
            .0;
        *app.world_mut().get_mut::<Interaction>(gain).unwrap() = Interaction::Pressed;
        app.update();
        assert_eq!(
            app.world().resource::<Menu>().editing.as_ref().unwrap().1,
            "12"
        );
        app.world_mut().resource_mut::<Menu>().editing = Some((Field::ChatGain, "NaN".into()));
        let apply = app
            .world_mut()
            .query_filtered::<Entity, With<Save>>()
            .single(app.world())
            .unwrap();
        *app.world_mut().get_mut::<Interaction>(apply).unwrap() = Interaction::Pressed;
        app.update();
        assert_eq!(app.world().resource::<Session>().options.browser_gain, 12.0);
        assert!(!app.world().resource::<Menu>().error.is_empty());
        app.world_mut().resource_mut::<Menu>().editing = Some((Field::ChatGain, "17".into()));
        *app.world_mut().get_mut::<Interaction>(apply).unwrap() = Interaction::Pressed;
        app.update();
        assert_eq!(app.world().resource::<Session>().options.browser_gain, 17.0);
        assert!(app.world().resource::<Menu>().editing.is_none());
        let session = app.world().resource::<Session>();
        assert!(session.options.demo && session.readers.is_empty());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F2);
        app.update();
        assert!(!app.world().resource::<Menu>().open);
        assert_eq!(
            app.world().get::<Node>(panel).unwrap().display,
            Display::None
        );
    }
}
