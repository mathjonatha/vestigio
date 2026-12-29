// GERADO por ferramentas/gerar_ffi.py a partir de vendor/cui/api.json. NÃO EDITAR.
// CUI 1.6.0 (MIT, ver vendor/cui/LICENSE)

use core::ffi::{c_char, c_int, c_uint, c_ulong, c_void};

#[repr(C)]
pub struct cui_app {
    _privado: [u8; 0],
}
pub type cui_axis_label_fn = Option<unsafe extern "C" fn(*mut c_void, f64, *mut c_char, usize)>;
#[repr(C)]
pub struct cui_ctx {
    _privado: [u8; 0],
}
pub type cui_file_list_fn = Option<unsafe extern "C" fn(*mut c_void, *const c_char, *mut cui_file_entry, c_int, *mut c_char, usize, bool) -> c_int>;
pub type cui_font = c_int;
pub type cui_gl_loader = Option<unsafe extern "C" fn(*const c_char) -> *mut c_void>;
#[repr(C)]
pub struct cui_gl_renderer {
    _privado: [u8; 0],
}
#[repr(C)]
pub struct cui_gpu_renderer {
    _privado: [u8; 0],
}
pub type cui_id = u32;
pub type cui_input_hook_fn = Option<unsafe extern "C" fn(*mut cui_ctx, *const cui_input_event, *mut c_void) -> bool>;
pub type cui_input_route_fn = Option<unsafe extern "C" fn(*mut cui_ctx, *mut c_void, *const cui_input_event) -> bool>;
pub type cui_paint_fn = Option<unsafe extern "C" fn(*mut cui_ctx, cui_rect, *mut c_void)>;
#[repr(C)]
pub struct cui_sw_renderer {
    _privado: [u8; 0],
}
pub type cui_texture = usize;

pub type cui_accent = c_int;
pub const CUI_ACCENT_NEUTRAL: cui_accent = 0;
pub const CUI_ACCENT_VIOLET: cui_accent = 1;
pub const CUI_ACCENT_BLUE: cui_accent = 2;
pub const CUI_ACCENT_GREEN: cui_accent = 3;
pub const CUI_ACCENT_AMBER: cui_accent = 4;
pub const CUI_ACCENT_ORANGE: cui_accent = 5;
pub const CUI_ACCENT_CORAL: cui_accent = 6;
pub const CUI_ACCENT_ROSE: cui_accent = 7;
pub const CUI_ACCENT_COUNT: cui_accent = 8;
pub type cui_align = c_int;
pub const CUI_ALIGN_DEFAULT: cui_align = 0;
pub const CUI_ALIGN_START: cui_align = 1;
pub const CUI_ALIGN_CENTER: cui_align = 2;
pub const CUI_ALIGN_END: cui_align = 3;
pub const CUI_ALIGN_STRETCH: cui_align = 4;
pub const CUI_ALIGN_BASELINE: cui_align = 5;
pub type cui_annotation_kind = c_int;
pub const CUI_ANNOTATION_X: cui_annotation_kind = 0;
pub const CUI_ANNOTATION_Y: cui_annotation_kind = 1;
pub const CUI_ANNOTATION_POINT: cui_annotation_kind = 2;
pub type cui_axis_units = c_int;
pub const CUI_AXIS_NUMBER: cui_axis_units = 0;
pub const CUI_AXIS_HOURS: cui_axis_units = 1;
pub type cui_board_cap = c_int;
pub const CUI_BOARD_CAP_NONE: cui_board_cap = 0;
pub const CUI_BOARD_CAP_ARROW: cui_board_cap = 1;
pub const CUI_BOARD_CAP_DOT: cui_board_cap = 2;
pub type cui_board_dash = c_int;
pub const CUI_BOARD_SOLID: cui_board_dash = 0;
pub const CUI_BOARD_DASHED: cui_board_dash = 1;
pub const CUI_BOARD_DOTTED: cui_board_dash = 2;
pub type cui_board_path = c_int;
pub const CUI_BOARD_CURVE: cui_board_path = 0;
pub const CUI_BOARD_STRAIGHT: cui_board_path = 1;
pub const CUI_BOARD_ELBOW: cui_board_path = 2;
pub type cui_button_variant = c_int;
pub const CUI_BUTTON_DEFAULT: cui_button_variant = 0;
pub const CUI_BUTTON_SECONDARY: cui_button_variant = 1;
pub const CUI_BUTTON_PRIMARY: cui_button_variant = 2;
pub const CUI_BUTTON_OUTLINE: cui_button_variant = 3;
pub const CUI_BUTTON_GHOST: cui_button_variant = 4;
pub const CUI_BUTTON_DANGER: cui_button_variant = 5;
pub const CUI_BUTTON_LINK: cui_button_variant = 6;
pub type cui_control_size = c_int;
pub const CUI_SIZE_MD: cui_control_size = 0;
pub const CUI_SIZE_SM: cui_control_size = 1;
pub const CUI_SIZE_LG: cui_control_size = 2;
pub type cui_cursor = c_int;
pub const CUI_CURSOR_ARROW: cui_cursor = 0;
pub const CUI_CURSOR_HAND: cui_cursor = 1;
pub const CUI_CURSOR_TEXT: cui_cursor = 2;
pub const CUI_CURSOR_RESIZE_EW: cui_cursor = 3;
pub const CUI_CURSOR_RESIZE_NS: cui_cursor = 4;
pub const CUI_CURSOR_MOVE: cui_cursor = 5;
pub const CUI_CURSOR_NOT_ALLOWED: cui_cursor = 6;
pub const CUI_CURSOR_COUNT: cui_cursor = 7;
pub type cui_curve_mode = c_int;
pub const CUI_CURVE_SMOOTH: cui_curve_mode = 0;
pub const CUI_CURVE_FREE: cui_curve_mode = 1;
pub const CUI_CURVE_LINEAR: cui_curve_mode = 2;
pub const CUI_CURVE_STEP: cui_curve_mode = 3;
pub type cui_diff_mode = c_int;
pub const CUI_DIFF_SPLIT: cui_diff_mode = 0;
pub const CUI_DIFF_INLINE: cui_diff_mode = 1;
pub type cui_diff_row_kind = c_int;
pub const CUI_DIFF_ROW_SAME: cui_diff_row_kind = 0;
pub const CUI_DIFF_ROW_REMOVED: cui_diff_row_kind = 1;
pub const CUI_DIFF_ROW_ADDED: cui_diff_row_kind = 2;
pub const CUI_DIFF_ROW_CHANGED: cui_diff_row_kind = 3;
pub const CUI_DIFF_ROW_FOLD: cui_diff_row_kind = 4;
pub type cui_dir = c_int;
pub const CUI_COLUMN: cui_dir = 0;
pub const CUI_ROW: cui_dir = 1;
pub const CUI_STACK: cui_dir = 2;
pub const CUI_GRID: cui_dir = 3;
pub type cui_direction = c_int;
pub const CUI_DIRECTION_INHERIT: cui_direction = 0;
pub const CUI_DIRECTION_LTR: cui_direction = 1;
pub const CUI_DIRECTION_RTL: cui_direction = 2;
pub const CUI_DIRECTION_AUTO: cui_direction = 3;
pub type cui_elevation = c_int;
pub const CUI_ELEVATION_NONE: cui_elevation = 0;
pub const CUI_ELEVATION_RESTING: cui_elevation = 1;
pub const CUI_ELEVATION_RAISED: cui_elevation = 2;
pub const CUI_ELEVATION_FLOATING: cui_elevation = 3;
pub type cui_file_dialog_kind = c_int;
pub const CUI_FILE_OPEN: cui_file_dialog_kind = 0;
pub const CUI_FILE_SAVE: cui_file_dialog_kind = 1;
pub const CUI_FILE_FOLDER: cui_file_dialog_kind = 2;
pub type cui_format_align = c_int;
pub const CUI_FORMAT_ALIGN_LEFT: cui_format_align = 0;
pub const CUI_FORMAT_ALIGN_CENTER: cui_format_align = 1;
pub const CUI_FORMAT_ALIGN_RIGHT: cui_format_align = 2;
pub const CUI_FORMAT_ALIGN_JUSTIFY: cui_format_align = 3;
pub type cui_format_list = c_int;
pub const CUI_FORMAT_LIST_NONE: cui_format_list = 0;
pub const CUI_FORMAT_LIST_BULLETS: cui_format_list = 1;
pub const CUI_FORMAT_LIST_NUMBERS: cui_format_list = 2;
pub const CUI_FORMAT_LIST_CHECKS: cui_format_list = 3;
pub type cui_gantt_state = c_int;
pub const CUI_GANTT_AUTO: cui_gantt_state = 0;
pub const CUI_GANTT_DONE: cui_gantt_state = 1;
pub const CUI_GANTT_ACTIVE: cui_gantt_state = 2;
pub const CUI_GANTT_PLANNED: cui_gantt_state = 3;
pub type cui_gauge_style = c_int;
pub const CUI_GAUGE_AUTO: cui_gauge_style = 0;
pub const CUI_GAUGE_ARC: cui_gauge_style = 1;
pub const CUI_GAUGE_SEGMENTS: cui_gauge_style = 2;
pub const CUI_GAUGE_RING: cui_gauge_style = 3;
pub type cui_gradient_track = c_int;
pub const CUI_GRADIENT_HUE: cui_gradient_track = 0;
pub const CUI_GRADIENT_TEMPERATURE: cui_gradient_track = 1;
pub const CUI_GRADIENT_OPACITY: cui_gradient_track = 2;
pub type cui_graph_edge_style = c_int;
pub const CUI_GRAPH_EDGE_SOLID: cui_graph_edge_style = 0;
pub const CUI_GRAPH_EDGE_DASHED: cui_graph_edge_style = 1;
pub const CUI_GRAPH_EDGE_DOTTED: cui_graph_edge_style = 2;
pub type cui_http_method = c_int;
pub const CUI_HTTP_GET: cui_http_method = 0;
pub const CUI_HTTP_POST: cui_http_method = 1;
pub const CUI_HTTP_PUT: cui_http_method = 2;
pub const CUI_HTTP_PATCH: cui_http_method = 3;
pub const CUI_HTTP_DELETE: cui_http_method = 4;
pub const CUI_HTTP_HEAD: cui_http_method = 5;
pub const CUI_HTTP_OPTIONS: cui_http_method = 6;
pub type cui_input_event_kind = c_int;
pub const CUI_INPUT_MOUSE_MOVE: cui_input_event_kind = 0;
pub const CUI_INPUT_MOUSE_BUTTON: cui_input_event_kind = 1;
pub const CUI_INPUT_MOUSE_LEAVE: cui_input_event_kind = 2;
pub const CUI_INPUT_SCROLL: cui_input_event_kind = 3;
pub const CUI_INPUT_KEY: cui_input_event_kind = 4;
pub const CUI_INPUT_TEXT: cui_input_event_kind = 5;
pub const CUI_INPUT_FOCUS: cui_input_event_kind = 6;
pub const CUI_INPUT_TOUCH: cui_input_event_kind = 7;
pub const CUI_INPUT_TOUCH_MOVE: cui_input_event_kind = 8;
pub const CUI_INPUT_SCROLL_PHASE: cui_input_event_kind = 9;
pub const CUI_INPUT_PINCH: cui_input_event_kind = 10;
pub type cui_job_status = c_int;
pub const CUI_JOB_PENDING: cui_job_status = 0;
pub const CUI_JOB_RUNNING: cui_job_status = 1;
pub const CUI_JOB_PASSED: cui_job_status = 2;
pub const CUI_JOB_FAILED: cui_job_status = 3;
pub const CUI_JOB_SKIPPED: cui_job_status = 4;
pub const CUI_JOB_CANCELED: cui_job_status = 5;
pub type cui_justify = c_int;
pub const CUI_JUSTIFY_START: cui_justify = 0;
pub const CUI_JUSTIFY_CENTER: cui_justify = 1;
pub const CUI_JUSTIFY_END: cui_justify = 2;
pub const CUI_JUSTIFY_BETWEEN: cui_justify = 3;
pub const CUI_JUSTIFY_AROUND: cui_justify = 4;
pub type cui_key = c_int;
pub const CUI_KEY_NONE: cui_key = 0;
pub const CUI_KEY_TAB: cui_key = 1;
pub const CUI_KEY_ENTER: cui_key = 2;
pub const CUI_KEY_ESCAPE: cui_key = 3;
pub const CUI_KEY_BACKSPACE: cui_key = 4;
pub const CUI_KEY_DELETE: cui_key = 5;
pub const CUI_KEY_SPACE: cui_key = 6;
pub const CUI_KEY_LEFT: cui_key = 7;
pub const CUI_KEY_RIGHT: cui_key = 8;
pub const CUI_KEY_UP: cui_key = 9;
pub const CUI_KEY_DOWN: cui_key = 10;
pub const CUI_KEY_HOME: cui_key = 11;
pub const CUI_KEY_END: cui_key = 12;
pub const CUI_KEY_PAGE_UP: cui_key = 13;
pub const CUI_KEY_PAGE_DOWN: cui_key = 14;
pub const CUI_KEY_A: cui_key = 15;
pub const CUI_KEY_B: cui_key = 16;
pub const CUI_KEY_C: cui_key = 17;
pub const CUI_KEY_D: cui_key = 18;
pub const CUI_KEY_E: cui_key = 19;
pub const CUI_KEY_F: cui_key = 20;
pub const CUI_KEY_G: cui_key = 21;
pub const CUI_KEY_H: cui_key = 22;
pub const CUI_KEY_I: cui_key = 23;
pub const CUI_KEY_J: cui_key = 24;
pub const CUI_KEY_K: cui_key = 25;
pub const CUI_KEY_L: cui_key = 26;
pub const CUI_KEY_M: cui_key = 27;
pub const CUI_KEY_N: cui_key = 28;
pub const CUI_KEY_O: cui_key = 29;
pub const CUI_KEY_P: cui_key = 30;
pub const CUI_KEY_Q: cui_key = 31;
pub const CUI_KEY_R: cui_key = 32;
pub const CUI_KEY_S: cui_key = 33;
pub const CUI_KEY_T: cui_key = 34;
pub const CUI_KEY_U: cui_key = 35;
pub const CUI_KEY_V: cui_key = 36;
pub const CUI_KEY_W: cui_key = 37;
pub const CUI_KEY_X: cui_key = 38;
pub const CUI_KEY_Y: cui_key = 39;
pub const CUI_KEY_Z: cui_key = 40;
pub const CUI_KEY_0: cui_key = 41;
pub const CUI_KEY_1: cui_key = 42;
pub const CUI_KEY_2: cui_key = 43;
pub const CUI_KEY_3: cui_key = 44;
pub const CUI_KEY_4: cui_key = 45;
pub const CUI_KEY_5: cui_key = 46;
pub const CUI_KEY_6: cui_key = 47;
pub const CUI_KEY_7: cui_key = 48;
pub const CUI_KEY_8: cui_key = 49;
pub const CUI_KEY_9: cui_key = 50;
pub const CUI_KEY_MINUS: cui_key = 51;
pub const CUI_KEY_EQUAL: cui_key = 52;
pub const CUI_KEY_COMMA: cui_key = 53;
pub const CUI_KEY_PERIOD: cui_key = 54;
pub const CUI_KEY_SLASH: cui_key = 55;
pub const CUI_KEY_F1: cui_key = 56;
pub const CUI_KEY_F2: cui_key = 57;
pub const CUI_KEY_F3: cui_key = 58;
pub const CUI_KEY_F4: cui_key = 59;
pub const CUI_KEY_F5: cui_key = 60;
pub const CUI_KEY_F6: cui_key = 61;
pub const CUI_KEY_F7: cui_key = 62;
pub const CUI_KEY_F8: cui_key = 63;
pub const CUI_KEY_F9: cui_key = 64;
pub const CUI_KEY_F10: cui_key = 65;
pub const CUI_KEY_F11: cui_key = 66;
pub const CUI_KEY_F12: cui_key = 67;
pub const CUI_KEY_LEFT_BRACKET: cui_key = 68;
pub const CUI_KEY_RIGHT_BRACKET: cui_key = 69;
pub const CUI_KEY_SEMICOLON: cui_key = 70;
pub const CUI_KEY_APOSTROPHE: cui_key = 71;
pub const CUI_KEY_BACKSLASH: cui_key = 72;
pub const CUI_KEY_GRAVE: cui_key = 73;
pub const CUI_KEY_COUNT: cui_key = 74;
pub type cui_loader_style = c_int;
pub const CUI_LOADER_DOTS: cui_loader_style = 0;
pub const CUI_LOADER_BARS: cui_loader_style = 1;
pub const CUI_LOADER_PULSE: cui_loader_style = 2;
pub const CUI_LOADER_ORBIT: cui_loader_style = 3;
pub const CUI_LOADER_GRID: cui_loader_style = 4;
pub type cui_log_level = c_int;
pub const CUI_LOG_TRACE: cui_log_level = 0;
pub const CUI_LOG_DEBUG: cui_log_level = 1;
pub const CUI_LOG_INFO: cui_log_level = 2;
pub const CUI_LOG_WARN: cui_log_level = 3;
pub const CUI_LOG_ERROR: cui_log_level = 4;
pub const CUI_LOG_LEVEL_COUNT: cui_log_level = 5;
pub type cui_mod = c_int;
pub const CUI_MOD_SHIFT: cui_mod = 1;
pub const CUI_MOD_CTRL: cui_mod = 2;
pub const CUI_MOD_ALT: cui_mod = 4;
pub const CUI_MOD_SUPER: cui_mod = 8;
pub type cui_mouse_button = c_int;
pub const CUI_MOUSE_LEFT: cui_mouse_button = 0;
pub const CUI_MOUSE_RIGHT: cui_mouse_button = 1;
pub const CUI_MOUSE_MIDDLE: cui_mouse_button = 2;
pub type cui_placement = c_int;
pub const CUI_PLACE_BOTTOM_START: cui_placement = 0;
pub const CUI_PLACE_BOTTOM: cui_placement = 1;
pub const CUI_PLACE_BOTTOM_END: cui_placement = 2;
pub const CUI_PLACE_TOP_START: cui_placement = 3;
pub const CUI_PLACE_TOP: cui_placement = 4;
pub const CUI_PLACE_TOP_END: cui_placement = 5;
pub const CUI_PLACE_RIGHT_START: cui_placement = 6;
pub const CUI_PLACE_LEFT_START: cui_placement = 7;
pub const CUI_PLACE_RIGHT: cui_placement = 8;
pub const CUI_PLACE_LEFT: cui_placement = 9;
pub type cui_query_type = c_int;
pub const CUI_QUERY_TEXT: cui_query_type = 0;
pub const CUI_QUERY_NUMBER: cui_query_type = 1;
pub const CUI_QUERY_CHOICE: cui_query_type = 2;
pub const CUI_QUERY_BOOL: cui_query_type = 3;
pub type cui_renderer_kind = c_int;
pub const CUI_RENDERER_AUTO: cui_renderer_kind = 0;
pub const CUI_RENDERER_OPENGL: cui_renderer_kind = 1;
pub const CUI_RENDERER_SOFTWARE: cui_renderer_kind = 2;
pub const CUI_RENDERER_GPU: cui_renderer_kind = 3;
pub type cui_scroll_phase = c_int;
pub const CUI_SCROLL_WHEEL: cui_scroll_phase = 0;
pub const CUI_SCROLL_FINGERS: cui_scroll_phase = 1;
pub const CUI_SCROLL_MOMENTUM: cui_scroll_phase = 2;
pub const CUI_SCROLL_CANCELLED: cui_scroll_phase = 3;
pub type cui_severity = c_int;
pub const CUI_SEVERITY_ERROR: cui_severity = 0;
pub const CUI_SEVERITY_WARNING: cui_severity = 1;
pub const CUI_SEVERITY_INFO: cui_severity = 2;
pub const CUI_SEVERITY_HINT: cui_severity = 3;
pub type cui_side = c_int;
pub const CUI_SIDE_RIGHT: cui_side = 0;
pub const CUI_SIDE_LEFT: cui_side = 1;
pub const CUI_SIDE_BOTTOM: cui_side = 2;
pub const CUI_SIDE_TOP: cui_side = 3;
pub type cui_size_kind = c_int;
pub const CUI_SIZE_FIT: cui_size_kind = 0;
pub const CUI_SIZE_GROW: cui_size_kind = 1;
pub const CUI_SIZE_FIXED: cui_size_kind = 2;
pub const CUI_SIZE_PERCENT: cui_size_kind = 3;
pub type cui_spinner_style = c_int;
pub const CUI_SPINNER_ARC: cui_spinner_style = 0;
pub const CUI_SPINNER_COMET: cui_spinner_style = 1;
pub const CUI_SPINNER_DOT_MATRIX: cui_spinner_style = 2;
pub const CUI_SPINNER_FILL_DRAIN: cui_spinner_style = 3;
pub const CUI_SPINNER_RADAR: cui_spinner_style = 4;
pub const CUI_SPINNER_RIPPLE: cui_spinner_style = 5;
pub const CUI_SPINNER_UPLOAD: cui_spinner_style = 6;
pub const CUI_SPINNER_DOWNLOAD: cui_spinner_style = 7;
pub const CUI_SPINNER_TRANSFER: cui_spinner_style = 8;
pub const CUI_SPINNER_ORBIT: cui_spinner_style = 9;
pub const CUI_SPINNER_BOUNCE: cui_spinner_style = 10;
pub const CUI_SPINNER_SCAN: cui_spinner_style = 11;
pub const CUI_SPINNER_PULSE: cui_spinner_style = 12;
pub const CUI_SPINNER_SPIRAL: cui_spinner_style = 13;
pub const CUI_SPINNER_PLASMA: cui_spinner_style = 14;
pub type cui_status = c_int;
pub const CUI_STATUS_IDLE: cui_status = 0;
pub const CUI_STATUS_BUSY: cui_status = 1;
pub const CUI_STATUS_SUCCESS: cui_status = 2;
pub const CUI_STATUS_ERROR: cui_status = 3;
pub type cui_sw_format = c_int;
pub const CUI_SW_RGBA: cui_sw_format = 0;
pub const CUI_SW_BGRA: cui_sw_format = 1;
pub type cui_tabs_variant = c_int;
pub const CUI_TABS_UNDERLINE: cui_tabs_variant = 0;
pub const CUI_TABS_PILL: cui_tabs_variant = 1;
pub type cui_tag_status = c_int;
pub const CUI_TAG_PENDING: cui_tag_status = 0;
pub const CUI_TAG_IN_PROGRESS: cui_tag_status = 1;
pub const CUI_TAG_SUBMITTED: cui_tag_status = 2;
pub const CUI_TAG_IN_REVIEW: cui_tag_status = 3;
pub const CUI_TAG_SUCCESS: cui_tag_status = 4;
pub const CUI_TAG_FAILED: cui_tag_status = 5;
pub const CUI_TAG_EXPIRED: cui_tag_status = 6;
pub const CUI_TAG_CUSTOM: cui_tag_status = 7;
pub type cui_task_status = c_int;
pub const CUI_TASK_PENDING: cui_task_status = 0;
pub const CUI_TASK_RUNNING: cui_task_status = 1;
pub const CUI_TASK_DONE: cui_task_status = 2;
pub const CUI_TASK_FAILED: cui_task_status = 3;
pub const CUI_TASK_SKIPPED: cui_task_status = 4;
pub type cui_text_align = c_int;
pub const CUI_TEXT_START: cui_text_align = 0;
pub const CUI_TEXT_CENTER: cui_text_align = 1;
pub const CUI_TEXT_RIGHT: cui_text_align = 2;
pub const CUI_TEXT_LEFT: cui_text_align = 3;
pub const CUI_TEXT_END: cui_text_align = 4;
pub type cui_texture_format = c_int;
pub const CUI_TEXTURE_R8: cui_texture_format = 1;
pub const CUI_TEXTURE_RGBA8: cui_texture_format = 4;
pub type cui_theme_mode = c_int;
pub const CUI_THEME_LIGHT: cui_theme_mode = 0;
pub const CUI_THEME_DARK: cui_theme_mode = 1;
pub type cui_timeline_ruler = c_int;
pub const CUI_TIMELINE_FRAMES: cui_timeline_ruler = 0;
pub const CUI_TIMELINE_SECONDS: cui_timeline_ruler = 1;
pub const CUI_TIMELINE_TIMECODE: cui_timeline_ruler = 2;
pub type cui_title_bar_hit = c_int;
pub const CUI_TITLE_BAR_NONE: cui_title_bar_hit = 0;
pub const CUI_TITLE_BAR_CAPTION: cui_title_bar_hit = 1;
pub const CUI_TITLE_BAR_MAXIMIZE: cui_title_bar_hit = 2;
pub type cui_token = c_int;
pub const CUI_TOKEN_NONE: cui_token = 0;
pub const CUI_TOKEN_BACKGROUND: cui_token = 1;
pub const CUI_TOKEN_SURFACE: cui_token = 2;
pub const CUI_TOKEN_SURFACE_RAISED: cui_token = 3;
pub const CUI_TOKEN_SURFACE_MUTED: cui_token = 4;
pub const CUI_TOKEN_FOREGROUND: cui_token = 5;
pub const CUI_TOKEN_TEXT_SECONDARY: cui_token = 6;
pub const CUI_TOKEN_TEXT_MUTED: cui_token = 7;
pub const CUI_TOKEN_BORDER: cui_token = 8;
pub const CUI_TOKEN_BORDER_SUBTLE: cui_token = 9;
pub const CUI_TOKEN_BORDER_STRONG: cui_token = 10;
pub const CUI_TOKEN_ACCENT: cui_token = 11;
pub const CUI_TOKEN_ACCENT_STRONG: cui_token = 12;
pub const CUI_TOKEN_ACCENT_SUBTLE: cui_token = 13;
pub const CUI_TOKEN_ACCENT_FOREGROUND: cui_token = 14;
pub const CUI_TOKEN_SUCCESS: cui_token = 15;
pub const CUI_TOKEN_WARNING: cui_token = 16;
pub const CUI_TOKEN_DANGER: cui_token = 17;
pub const CUI_TOKEN_INFO: cui_token = 18;
pub const CUI_TOKEN_CONTROL_ON: cui_token = 19;
pub const CUI_TOKEN_CONTROL_GLYPH: cui_token = 20;
pub const CUI_TOKEN_CONTROL_TRACK: cui_token = 21;
pub const CUI_TOKEN_CONTROL_TRACK_HOVER: cui_token = 22;
pub const CUI_TOKEN_CONTROL_THUMB: cui_token = 23;
pub const CUI_TOKEN_CONTROL_THUMB_ON: cui_token = 24;
pub const CUI_TOKEN_HOVER: cui_token = 25;
pub const CUI_TOKEN_ACTIVE: cui_token = 26;
pub const CUI_TOKEN_SCRIM: cui_token = 27;
pub const CUI_TOKEN_FOCUS_RING: cui_token = 28;
pub const CUI_TOKEN_SERIES_1: cui_token = 29;
pub const CUI_TOKEN_SERIES_2: cui_token = 30;
pub const CUI_TOKEN_SERIES_3: cui_token = 31;
pub const CUI_TOKEN_SERIES_4: cui_token = 32;
pub const CUI_TOKEN_SERIES_5: cui_token = 33;
pub const CUI_TOKEN_SERIES_6: cui_token = 34;
pub const CUI_TOKEN_COUNT: cui_token = 35;
pub type cui_tone = c_int;
pub const CUI_TONE_NEUTRAL: cui_tone = 0;
pub const CUI_TONE_INFO: cui_tone = 1;
pub const CUI_TONE_SUCCESS: cui_tone = 2;
pub const CUI_TONE_WARNING: cui_tone = 3;
pub const CUI_TONE_DANGER: cui_tone = 4;
pub const CUI_TONE_VIOLET: cui_tone = 5;
pub const CUI_TONE_TEAL: cui_tone = 6;
pub const CUI_TONE_ROSE: cui_tone = 7;
pub const CUI_TONE_ACCENT: cui_tone = 8;
pub type cui_toolbar_style = c_int;
pub const CUI_TOOLBAR_PLAIN: cui_toolbar_style = 0;
pub const CUI_TOOLBAR_GROUPED: cui_toolbar_style = 1;
pub const CUI_TOOLBAR_FLOATING: cui_toolbar_style = 2;
pub type cui_voice_owner = c_int;
pub const CUI_VOICE_YOU: cui_voice_owner = 0;
pub const CUI_VOICE_REPLY: cui_voice_owner = 1;
pub type cui_voice_state = c_int;
pub const CUI_VOICE_IDLE: cui_voice_state = 0;
pub const CUI_VOICE_LISTENING: cui_voice_state = 1;
pub const CUI_VOICE_THINKING: cui_voice_state = 2;
pub const CUI_VOICE_SPEAKING: cui_voice_state = 3;
pub const CUI_VOICE_MUTED: cui_voice_state = 4;
pub type cui_window_backdrop = c_int;
pub const CUI_BACKDROP_NONE: cui_window_backdrop = 0;
pub const CUI_BACKDROP_TRANSLUCENT: cui_window_backdrop = 1;
pub const CUI_BACKDROP_BLUR: cui_window_backdrop = 2;
pub const CUI_BACKDROP_BLUR_ALWAYS: cui_window_backdrop = 3;
pub const CUI_BACKDROP_WINDOW: cui_window_backdrop = 4;
pub const CUI_BACKDROP_SIDEBAR: cui_window_backdrop = 5;
pub const CUI_BACKDROP_POPOVER: cui_window_backdrop = 6;
pub type cui_window_button = c_int;
pub const CUI_WINDOW_BUTTON_MINIMIZE: cui_window_button = 0;
pub const CUI_WINDOW_BUTTON_MAXIMIZE: cui_window_button = 1;
pub const CUI_WINDOW_BUTTON_RESTORE: cui_window_button = 2;
pub const CUI_WINDOW_BUTTON_CLOSE: cui_window_button = 3;
pub type cui_window_state = c_int;
pub const CUI_WINDOW_NORMAL: cui_window_state = 0;
pub const CUI_WINDOW_MAXIMIZED: cui_window_state = 1;
pub const CUI_WINDOW_MINIMIZED: cui_window_state = 2;
pub const CUI_WINDOW_FULLSCREEN: cui_window_state = 3;
pub const CUI_FONT_BODY: c_int = 0;
pub const CUI_FONT_MEDIUM: c_int = 1;
pub const CUI_FONT_DISPLAY: c_int = 2;
pub const CUI_FONT_MONO: c_int = 3;
pub const CUI_FONT_ICONS: c_int = 4;
pub const CUI_CHANGED: c_int = 1;
pub const CUI_SUBMITTED: c_int = 2;
pub const CUI_FOCUSED: c_int = 4;
pub const CUI_BLURRED: c_int = 8;
pub const CUI_TOUR_NONE: c_int = 0;
pub const CUI_TOUR_NEXT: c_int = 1;
pub const CUI_TOUR_BACK: c_int = 2;
pub const CUI_TOUR_DONE: c_int = 3;
pub const CUI_TOUR_SKIPPED: c_int = 4;
pub const CUI_TREE_HAS_CHILDREN: c_int = 1;
pub const CUI_TREE_OPEN: c_int = 2;
pub const CUI_TREE_SELECTED: c_int = 4;
pub const CUI_TREE_LOADING: c_int = 8;
pub const CUI_TREE_DROP_BEFORE: c_int = 0;
pub const CUI_TREE_DROP_INSIDE: c_int = 1;
pub const CUI_TREE_DROP_AFTER: c_int = 2;
pub const CUI_DIFF_IGNORE_EOL: c_int = 1;
pub const CUI_COMMENT_LIKE: c_int = 1;
pub const CUI_COMMENT_REPLY: c_int = 2;
pub const CUI_PLAYER_TOGGLE: c_int = 1;
pub const CUI_PLAYER_PREV: c_int = 2;
pub const CUI_PLAYER_NEXT: c_int = 4;
pub const CUI_PLAYER_SEEK: c_int = 8;
pub const CUI_PLAYER_SPEED: c_int = 16;
pub const CUI_RESPONSE_COPY: c_int = 1;
pub const CUI_RESPONSE_REGENERATE: c_int = 2;
pub const CUI_RESPONSE_UP: c_int = 4;
pub const CUI_RESPONSE_DOWN: c_int = 8;
pub const CUI_RESPONSE_SHARE: c_int = 16;
pub const CUI_COMPOSER_SEND: c_int = 1;
pub const CUI_COMPOSER_STOP: c_int = 2;
pub const CUI_COMPOSER_ATTACH: c_int = 4;
pub const CUI_COMPOSER_REMOVE: c_int = 8;
pub const CUI_COMPOSER_MODEL: c_int = 16;
pub const CUI_COMPOSER_RECORD: c_int = 32;
pub const CUI_COMPOSER_CANCEL: c_int = 64;
pub const CUI_COMPOSER_VOICE: c_int = 128;
pub const CUI_VOICE_SESSION_MUTE: c_int = 1;
pub const CUI_VOICE_SESSION_END: c_int = 2;
pub const CUI_WELL_CHANGED: c_int = 1;
pub const CUI_WELL_ACTION: c_int = 2;
pub const CUI_REGEX_ICASE: c_int = 1;
pub const CUI_REGEX_MULTILINE: c_int = 2;
pub const CUI_REGEX_DOTALL: c_int = 4;
pub const CUI_FORMAT_CHANGED: c_int = 1;
pub const CUI_FORMAT_LINK: c_int = 2;
pub const CUI_FORMAT_DELETE: c_int = 4;
pub const CUI_FORMAT_MORE: c_int = 8;
pub const CUI_CANVAS_ZOOMED: c_int = 1;
pub const CUI_CANVAS_FIT: c_int = 2;
pub const CUI_CANVAS_TOGGLED: c_int = 4;
pub const CUI_SELECTION_NONE: c_int = -1;
pub const CUI_SELECTION_CLEARED: c_int = -2;
pub const CUI_SHADE_TEXT: c_int = 0;
pub const CUI_SHADE_RRECT: c_int = 1;
pub const CUI_SHADE_SHADOW: c_int = 2;
pub const CUI_SHADE_IMAGE: c_int = 3;
pub const CUI_SHADE_SOLID: c_int = 4;
pub const CUI_SHADE_DITHER: c_int = 5;
pub const CUI_FLAG_ENVS: c_int = 8;
pub const CUI_REGEX_GROUPS: c_int = 10;
pub const CUI_TOUCH_MAX: c_int = 10;
pub const CUI_VERSION_MAJOR: c_int = 1;
pub const CUI_VERSION_MINOR: c_int = 6;
pub const CUI_VERSION_PATCH: c_int = 0;

pub const CUI_ICON_CHECK: &core::ffi::CStr = c"\u{e06c}";
pub const CUI_ICON_X: &core::ffi::CStr = c"\u{e1b2}";
pub const CUI_ICON_PLUS: &core::ffi::CStr = c"\u{e13d}";
pub const CUI_ICON_MINUS: &core::ffi::CStr = c"\u{e11c}";
pub const CUI_ICON_CHEVRON_DOWN: &core::ffi::CStr = c"\u{e06d}";
pub const CUI_ICON_CHEVRON_UP: &core::ffi::CStr = c"\u{e070}";
pub const CUI_ICON_CHEVRON_LEFT: &core::ffi::CStr = c"\u{e06e}";
pub const CUI_ICON_CHEVRON_RIGHT: &core::ffi::CStr = c"\u{e06f}";
pub const CUI_ICON_CHEVRONS_UP_DOWN: &core::ffi::CStr = c"\u{e211}";
pub const CUI_ICON_CHEVRONS_LEFT: &core::ffi::CStr = c"\u{e072}";
pub const CUI_ICON_CHEVRONS_RIGHT: &core::ffi::CStr = c"\u{e073}";
pub const CUI_ICON_SEARCH: &core::ffi::CStr = c"\u{e151}";
pub const CUI_ICON_SETTINGS: &core::ffi::CStr = c"\u{e154}";
pub const CUI_ICON_USER: &core::ffi::CStr = c"\u{e19f}";
pub const CUI_ICON_USERS: &core::ffi::CStr = c"\u{e1a4}";
pub const CUI_ICON_HOUSE: &core::ffi::CStr = c"\u{e0f5}";
pub const CUI_ICON_BELL: &core::ffi::CStr = c"\u{e059}";
pub const CUI_ICON_MAIL: &core::ffi::CStr = c"\u{e10f}";
pub const CUI_ICON_CALENDAR: &core::ffi::CStr = c"\u{e063}";
pub const CUI_ICON_CLOCK: &core::ffi::CStr = c"\u{e087}";
pub const CUI_ICON_TRASH_2: &core::ffi::CStr = c"\u{e18e}";
pub const CUI_ICON_PENCIL: &core::ffi::CStr = c"\u{e1f9}";
pub const CUI_ICON_COPY: &core::ffi::CStr = c"\u{e09e}";
pub const CUI_ICON_CHECK_CHECK: &core::ffi::CStr = c"\u{e38e}";
pub const CUI_ICON_EYE: &core::ffi::CStr = c"\u{e0ba}";
pub const CUI_ICON_EYE_OFF: &core::ffi::CStr = c"\u{e0bb}";
pub const CUI_ICON_LOCK: &core::ffi::CStr = c"\u{e10b}";
pub const CUI_ICON_UNLOCK: &core::ffi::CStr = c"\u{e10c}";
pub const CUI_ICON_STAR: &core::ffi::CStr = c"\u{e176}";
pub const CUI_ICON_HEART: &core::ffi::CStr = c"\u{e0f2}";
pub const CUI_ICON_INFO: &core::ffi::CStr = c"\u{e0f9}";
pub const CUI_ICON_CIRCLE_ALERT: &core::ffi::CStr = c"\u{e077}";
pub const CUI_ICON_TRIANGLE_ALERT: &core::ffi::CStr = c"\u{e193}";
pub const CUI_ICON_CIRCLE_CHECK: &core::ffi::CStr = c"\u{e226}";
pub const CUI_ICON_CIRCLE_X: &core::ffi::CStr = c"\u{e084}";
pub const CUI_ICON_CIRCLE_HELP: &core::ffi::CStr = c"\u{e082}";
pub const CUI_ICON_ELLIPSIS: &core::ffi::CStr = c"\u{e0b6}";
pub const CUI_ICON_ELLIPSIS_VERTICAL: &core::ffi::CStr = c"\u{e0b7}";
pub const CUI_ICON_MENU: &core::ffi::CStr = c"\u{e115}";
pub const CUI_ICON_PANEL_LEFT: &core::ffi::CStr = c"\u{e12a}";
pub const CUI_ICON_SUN: &core::ffi::CStr = c"\u{e178}";
pub const CUI_ICON_MOON: &core::ffi::CStr = c"\u{e11e}";
pub const CUI_ICON_MONITOR: &core::ffi::CStr = c"\u{e11d}";
pub const CUI_ICON_DOWNLOAD: &core::ffi::CStr = c"\u{e0b2}";
pub const CUI_ICON_UPLOAD: &core::ffi::CStr = c"\u{e19e}";
pub const CUI_ICON_FILE: &core::ffi::CStr = c"\u{e0c0}";
pub const CUI_ICON_FOLDER: &core::ffi::CStr = c"\u{e0d7}";
pub const CUI_ICON_FOLDER_OPEN: &core::ffi::CStr = c"\u{e247}";
pub const CUI_ICON_IMAGE: &core::ffi::CStr = c"\u{e0f6}";
pub const CUI_ICON_LINK: &core::ffi::CStr = c"\u{e102}";
pub const CUI_ICON_EXTERNAL_LINK: &core::ffi::CStr = c"\u{e0b9}";
pub const CUI_ICON_LOG_OUT: &core::ffi::CStr = c"\u{e10e}";
pub const CUI_ICON_LOG_IN: &core::ffi::CStr = c"\u{e10d}";
pub const CUI_ICON_ARROW_RIGHT: &core::ffi::CStr = c"\u{e049}";
pub const CUI_ICON_ARROW_LEFT: &core::ffi::CStr = c"\u{e048}";
pub const CUI_ICON_ARROW_UP: &core::ffi::CStr = c"\u{e04a}";
pub const CUI_ICON_ARROW_DOWN: &core::ffi::CStr = c"\u{e042}";
pub const CUI_ICON_ARROW_UP_RIGHT: &core::ffi::CStr = c"\u{e04d}";
pub const CUI_ICON_REFRESH_CW: &core::ffi::CStr = c"\u{e145}";
pub const CUI_ICON_ROTATE_CCW: &core::ffi::CStr = c"\u{e148}";
pub const CUI_ICON_FILTER: &core::ffi::CStr = c"\u{e0dc}";
pub const CUI_ICON_SLIDERS_HORIZONTAL: &core::ffi::CStr = c"\u{e29a}";
pub const CUI_ICON_GRIP_VERTICAL: &core::ffi::CStr = c"\u{e0eb}";
pub const CUI_ICON_LAYOUT_DASHBOARD: &core::ffi::CStr = c"\u{e1c1}";
pub const CUI_ICON_CHART_BAR: &core::ffi::CStr = c"\u{e2a2}";
pub const CUI_ICON_CHART_LINE: &core::ffi::CStr = c"\u{e2a5}";
pub const CUI_ICON_CHART_PIE: &core::ffi::CStr = c"\u{e06b}";
pub const CUI_ICON_INBOX: &core::ffi::CStr = c"\u{e0f7}";
pub const CUI_ICON_SEND: &core::ffi::CStr = c"\u{e152}";
pub const CUI_ICON_MESSAGE_SQUARE: &core::ffi::CStr = c"\u{e117}";
pub const CUI_ICON_BOOKMARK: &core::ffi::CStr = c"\u{e060}";
pub const CUI_ICON_TAG: &core::ffi::CStr = c"\u{e17f}";
pub const CUI_ICON_ZAP: &core::ffi::CStr = c"\u{e1b4}";
pub const CUI_ICON_SPARKLES: &core::ffi::CStr = c"\u{e412}";
pub const CUI_ICON_SHIELD: &core::ffi::CStr = c"\u{e158}";
pub const CUI_ICON_CREDIT_CARD: &core::ffi::CStr = c"\u{e0aa}";
pub const CUI_ICON_GLOBE: &core::ffi::CStr = c"\u{e0e8}";
pub const CUI_ICON_MAP_PIN: &core::ffi::CStr = c"\u{e111}";
pub const CUI_ICON_PHONE: &core::ffi::CStr = c"\u{e133}";
pub const CUI_ICON_PLAY: &core::ffi::CStr = c"\u{e13c}";
pub const CUI_ICON_PAUSE: &core::ffi::CStr = c"\u{e12e}";
pub const CUI_ICON_SQUARE_TERMINAL: &core::ffi::CStr = c"\u{e20a}";
pub const CUI_ICON_CODE: &core::ffi::CStr = c"\u{e093}";
pub const CUI_ICON_TERMINAL: &core::ffi::CStr = c"\u{e181}";
pub const CUI_ICON_COMMAND: &core::ffi::CStr = c"\u{e09a}";
pub const CUI_ICON_KEYBOARD: &core::ffi::CStr = c"\u{e284}";
pub const CUI_ICON_SAVE: &core::ffi::CStr = c"\u{e14d}";
pub const CUI_ICON_SHARE_2: &core::ffi::CStr = c"\u{e156}";
pub const CUI_ICON_CLOUD: &core::ffi::CStr = c"\u{e088}";
pub const CUI_ICON_DATABASE: &core::ffi::CStr = c"\u{e0ad}";
pub const CUI_ICON_SERVER: &core::ffi::CStr = c"\u{e153}";
pub const CUI_ICON_CPU: &core::ffi::CStr = c"\u{e0a9}";
pub const CUI_ICON_WIFI: &core::ffi::CStr = c"\u{e1ae}";
pub const CUI_ICON_BATTERY: &core::ffi::CStr = c"\u{e053}";
pub const CUI_ICON_VOLUME_2: &core::ffi::CStr = c"\u{e1ab}";
pub const CUI_ICON_VOLUME_X: &core::ffi::CStr = c"\u{e1ac}";
pub const CUI_ICON_MIC: &core::ffi::CStr = c"\u{e118}";
pub const CUI_ICON_CAMERA: &core::ffi::CStr = c"\u{e064}";
pub const CUI_ICON_VIDEO: &core::ffi::CStr = c"\u{e1a5}";
pub const CUI_ICON_MUSIC: &core::ffi::CStr = c"\u{e122}";
pub const CUI_ICON_PALETTE: &core::ffi::CStr = c"\u{e1dd}";
pub const CUI_ICON_TYPE: &core::ffi::CStr = c"\u{e198}";
pub const CUI_ICON_BOLD: &core::ffi::CStr = c"\u{e05d}";
pub const CUI_ICON_ITALIC: &core::ffi::CStr = c"\u{e0fb}";
pub const CUI_ICON_UNDERLINE: &core::ffi::CStr = c"\u{e19a}";
pub const CUI_ICON_ALIGN_LEFT: &core::ffi::CStr = c"\u{e185}";
pub const CUI_ICON_LIST: &core::ffi::CStr = c"\u{e106}";
pub const CUI_ICON_LIST_CHECKS: &core::ffi::CStr = c"\u{e1d0}";
pub const CUI_ICON_GRID_3X3: &core::ffi::CStr = c"\u{e0e9}";
pub const CUI_ICON_MAXIMIZE_2: &core::ffi::CStr = c"\u{e113}";
pub const CUI_ICON_MINIMIZE_2: &core::ffi::CStr = c"\u{e11b}";
pub const CUI_ICON_MOVE: &core::ffi::CStr = c"\u{e121}";
pub const CUI_ICON_ZOOM_IN: &core::ffi::CStr = c"\u{e1b6}";
pub const CUI_ICON_ZOOM_OUT: &core::ffi::CStr = c"\u{e1b7}";
pub const CUI_ICON_UNDO_2: &core::ffi::CStr = c"\u{e2a1}";
pub const CUI_ICON_REDO_2: &core::ffi::CStr = c"\u{e2a0}";
pub const CUI_ICON_LOADER_CIRCLE: &core::ffi::CStr = c"\u{e10a}";
pub const CUI_ICON_CIRCLE_DOT: &core::ffi::CStr = c"\u{e345}";
pub const CUI_ICON_DOT: &core::ffi::CStr = c"\u{e44f}";
pub const CUI_ICON_PLUS_CIRCLE: &core::ffi::CStr = c"\u{e081}";
pub const CUI_ICON_PACKAGE: &core::ffi::CStr = c"\u{e129}";
pub const CUI_ICON_BOX: &core::ffi::CStr = c"\u{e061}";
pub const CUI_ICON_LAYERS: &core::ffi::CStr = c"\u{e529}";
pub const CUI_ICON_GIT_BRANCH: &core::ffi::CStr = c"\u{e0e2}";
pub const CUI_ICON_ACTIVITY: &core::ffi::CStr = c"\u{e038}";
pub const CUI_ICON_TRENDING_UP: &core::ffi::CStr = c"\u{e191}";
pub const CUI_ICON_TRENDING_DOWN: &core::ffi::CStr = c"\u{e190}";
pub const CUI_ICON_DOLLAR_SIGN: &core::ffi::CStr = c"\u{e0b1}";
pub const CUI_ICON_SHOPPING_CART: &core::ffi::CStr = c"\u{e15c}";
pub const CUI_ICON_WALLET: &core::ffi::CStr = c"\u{e204}";
pub const CUI_ICON_BRIEFCASE: &core::ffi::CStr = c"\u{e062}";
pub const CUI_ICON_BUILDING_2: &core::ffi::CStr = c"\u{e290}";
pub const CUI_ICON_FLAG: &core::ffi::CStr = c"\u{e0d1}";
pub const CUI_ICON_GIFT: &core::ffi::CStr = c"\u{e0e1}";
pub const CUI_ICON_AWARD: &core::ffi::CStr = c"\u{e04f}";
pub const CUI_ICON_THUMBS_UP: &core::ffi::CStr = c"\u{e18a}";
pub const CUI_ICON_THUMBS_DOWN: &core::ffi::CStr = c"\u{e189}";
pub const CUI_ICON_SMILE: &core::ffi::CStr = c"\u{e164}";
pub const CUI_ICON_AT_SIGN: &core::ffi::CStr = c"\u{e04e}";
pub const CUI_ICON_HASH: &core::ffi::CStr = c"\u{e0ef}";
pub const CUI_ICON_PERCENT: &core::ffi::CStr = c"\u{e132}";
pub const CUI_ICON_PAPERCLIP: &core::ffi::CStr = c"\u{e12d}";
pub const CUI_ICON_PRINTER: &core::ffi::CStr = c"\u{e141}";
pub const CUI_ICON_SCISSORS: &core::ffi::CStr = c"\u{e14e}";
pub const CUI_ICON_CLIPBOARD: &core::ffi::CStr = c"\u{e085}";
pub const CUI_ICON_FILE_TEXT: &core::ffi::CStr = c"\u{e0cc}";
pub const CUI_ICON_NOTEBOOK_PEN: &core::ffi::CStr = c"\u{e596}";
pub const CUI_ICON_SQUARE_PEN: &core::ffi::CStr = c"\u{e172}";
pub const CUI_ICON_BADGE_CHECK: &core::ffi::CStr = c"\u{e241}";
pub const CUI_ICON_CIRCLE_USER: &core::ffi::CStr = c"\u{e461}";
pub const CUI_ICON_USER_PLUS: &core::ffi::CStr = c"\u{e1a2}";
pub const CUI_ICON_KEY_ROUND: &core::ffi::CStr = c"\u{e4a3}";
pub const CUI_ICON_FINGERPRINT: &core::ffi::CStr = c"\u{e2cb}";
pub const CUI_ICON_BUG: &core::ffi::CStr = c"\u{e20c}";
pub const CUI_ICON_ROCKET: &core::ffi::CStr = c"\u{e286}";
pub const CUI_ICON_TARGET: &core::ffi::CStr = c"\u{e180}";
pub const CUI_ICON_COMPASS: &core::ffi::CStr = c"\u{e09b}";
pub const CUI_ICON_HISTORY: &core::ffi::CStr = c"\u{e1f5}";
pub const CUI_ICON_ARCHIVE: &core::ffi::CStr = c"\u{e041}";
pub const CUI_ICON_CIRCLE: &core::ffi::CStr = c"\u{e076}";
pub const CUI_ICON_SQUARE_CHECK: &core::ffi::CStr = c"\u{e559}";
pub const CUI_ICON_SQUARE: &core::ffi::CStr = c"\u{e167}";
pub const CUI_ICON_SKIP_BACK: &core::ffi::CStr = c"\u{e15f}";
pub const CUI_ICON_SKIP_FORWARD: &core::ffi::CStr = c"\u{e160}";
pub const CUI_ICON_SHUFFLE: &core::ffi::CStr = c"\u{e15e}";
pub const CUI_ICON_REPEAT: &core::ffi::CStr = c"\u{e146}";
pub const CUI_ICON_RADIO: &core::ffi::CStr = c"\u{e142}";
pub const CUI_ICON_AUDIO_LINES: &core::ffi::CStr = c"\u{e55a}";

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_agent_plan_opts {
    pub _reservado: c_int,
    pub title: *const c_char,
}
impl Default for cui_agent_plan_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_agent_status_opts {
    pub _reservado: c_int,
    pub status: cui_task_status,
    pub seconds: f32,
    pub icon: *const c_char,
}
impl Default for cui_agent_status_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_alert_opts {
    pub _reservado: c_int,
    pub description: *const c_char,
    pub tone: cui_tone,
    pub icon: *const c_char,
    pub dismissible: bool,
}
impl Default for cui_alert_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_api_explorer_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub selected: *mut c_int,
}
impl Default for cui_api_explorer_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_aspect_picker_opts {
    pub _reservado: c_int,
    pub ratios: *const cui_aspect,
    pub count: c_int,
    pub custom: bool,
    pub custom_label: *const c_char,
    pub base: c_int,
    pub value: *const c_char,
    pub plain: bool,
}
impl Default for cui_aspect_picker_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_avatar_opts {
    pub _reservado: c_int,
    pub size: f32,
    pub image: cui_texture,
    pub status: *const c_char,
    pub square: bool,
}
impl Default for cui_avatar_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_badge_opts {
    pub _reservado: c_int,
    pub tone: cui_tone,
    pub dot: bool,
    pub solid: bool,
    pub icon: *const c_char,
    pub size: cui_control_size,
}
impl Default for cui_badge_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_banner_opts {
    pub _reservado: c_int,
    pub tone: cui_tone,
    pub icon: *const c_char,
    pub action: *const c_char,
    pub dismissible: bool,
}
impl Default for cui_banner_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_bar_list_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub format: *const c_char,
    pub max_rows: c_int,
    pub keep_order: bool,
    pub color: cui_color,
}
impl Default for cui_bar_list_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_blame_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub lang: *const c_char,
    pub now: i64,
    pub first_line: c_int,
}
impl Default for cui_blame_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_board_item_opts {
    pub _reservado: c_int,
    pub fill: cui_color,
    pub tone: cui_tone,
    pub border: cui_color,
    pub border_width: f32,
    pub radius: f32,
    pub pad: f32,
    pub min_width: f32,
    pub min_height: f32,
    pub fixed_size: bool,
    pub locked: bool,
}
impl Default for cui_board_item_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_board_link_opts {
    pub _reservado: c_int,
    pub path: cui_board_path,
    pub dash: cui_board_dash,
    pub start_cap: cui_board_cap,
    pub end_cap: cui_board_cap,
    pub label: *const c_char,
    pub label_edit: *mut c_char,
    pub label_cap: usize,
    pub width: f32,
    pub color: cui_color,
    pub tone: cui_tone,
}
impl Default for cui_board_link_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_board_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: cui_size,
    pub min_zoom: f32,
    pub max_zoom: f32,
    pub snap: f32,
    pub no_grid: bool,
    pub minimap: bool,
    pub drag_selects: bool,
    pub read_only: bool,
    pub no_connect: bool,
}
impl Default for cui_board_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_box {
    pub _reservado: c_int,
    pub id: *const c_char,
    pub dir: cui_dir,
    pub width: cui_size,
    pub height: cui_size,
    pub min_width: f32,
    pub max_width: f32,
    pub min_height: f32,
    pub max_height: f32,
    pub pad: f32,
    pub pad_x: f32,
    pub pad_y: f32,
    pub pad_top: f32,
    pub pad_right: f32,
    pub pad_bottom: f32,
    pub pad_left: f32,
    pub gap: f32,
    pub columns: c_int,
    pub min_column_width: f32,
    pub wrap: bool,
    pub align: cui_align,
    pub justify: cui_justify,
    pub bg: cui_color,
    pub border_color: cui_color,
    pub border: f32,
    pub radius: f32,
    pub radius_tl: f32,
    pub radius_tr: f32,
    pub radius_br: f32,
    pub radius_bl: f32,
    pub elevation: cui_elevation,
    pub scroll_x: bool,
    pub scroll_y: bool,
    pub clip: bool,
    pub opacity: f32,
    pub direction: cui_direction,
}
impl Default for cui_box {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_button_opts {
    pub _reservado: c_int,
    pub variant: cui_button_variant,
    pub size: cui_control_size,
    pub icon: *const c_char,
    pub icon_right: *const c_char,
    pub disabled: bool,
    pub loading: bool,
    pub full_width: bool,
    pub selected: bool,
    pub tooltip: *const c_char,
    pub shortcut: *const c_char,
    pub width: cui_size,
    pub color: cui_color,
}
impl Default for cui_button_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_calendar_heatmap_opts {
    pub _reservado: c_int,
    pub cell: f32,
    pub color: cui_color,
    pub format: *const c_char,
    pub unit: *const c_char,
}
impl Default for cui_calendar_heatmap_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_candlestick_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub labels: *const *const c_char,
    pub format: *const c_char,
    pub overlays: *const cui_series,
    pub overlay_count: c_int,
    pub no_volume: bool,
    pub ohlc: bool,
    pub up: cui_color,
    pub down: cui_color,
}
impl Default for cui_candlestick_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_canvas_controls_opts {
    pub _reservado: c_int,
    pub steps: *const f32,
    pub step_count: c_int,
    pub content: cui_rect,
    pub toggles: *const cui_canvas_toggle,
    pub toggle_count: c_int,
    pub no_fit: bool,
    pub start_side: bool,
}
impl Default for cui_canvas_controls_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_canvas_opts {
    pub focusable: bool,
    pub component_input: bool,
}
impl Default for cui_canvas_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_card_opts {
    pub _reservado: c_int,
    pub id: *const c_char,
    pub width: cui_size,
    pub height: cui_size,
    pub min_width: f32,
    pub max_width: f32,
    pub pad: f32,
    pub pad_x: f32,
    pub pad_y: f32,
    pub gap: f32,
    pub dir: cui_dir,
    pub align: cui_align,
    pub wrap: bool,
    pub hoverable: bool,
    pub muted: bool,
    pub selected: bool,
}
impl Default for cui_card_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_card_stack_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub visible: c_int,
}
impl Default for cui_card_stack_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_carousel_opts {
    pub _reservado: c_int,
    pub height: f32,
    pub auto_advance: f32,
    pub gap: f32,
    pub no_arrows: bool,
    pub no_dots: bool,
    pub r#loop: bool,
}
impl Default for cui_carousel_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_chart_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub labels: *const *const c_char,
    pub label_count: c_int,
    pub area: bool,
    pub no_grid: bool,
    pub no_legend: bool,
    pub stacked: bool,
    pub smooth: bool,
    pub format: *const c_char,
    pub min: f32,
    pub max: f32,
    pub annotations: *const cui_chart_annotation,
    pub annotation_count: c_int,
    pub dither: bool,
    pub x_min: f64,
    pub x_max: f64,
}
impl Default for cui_chart_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_chat_opts {
    pub _reservado: c_int,
    pub mine: bool,
    pub author: *const c_char,
    pub time: *const c_char,
    pub status: *const c_char,
    pub grouped: bool,
    pub last_in_group: bool,
    pub avatar: cui_texture,
    pub markdown: bool,
    pub markdown_result: *mut cui_markdown_result,
}
impl Default for cui_chat_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_check_opts {
    pub _reservado: c_int,
    pub description: *const c_char,
    pub disabled: bool,
    pub indeterminate: bool,
}
impl Default for cui_check_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_checklist_opts {
    pub _reservado: c_int,
    pub title: *const c_char,
    pub description: *const c_char,
}
impl Default for cui_checklist_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_chip_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub disabled: bool,
}
impl Default for cui_chip_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_code_editor_opts {
    pub _reservado: c_int,
    pub lang: *const c_char,
    pub width: cui_size,
    pub height: f32,
    pub size: f32,
    pub tab_size: c_int,
    pub use_tabs: bool,
    pub read_only: bool,
    pub no_line_numbers: bool,
    pub autofocus: bool,
    pub placeholder: *const c_char,
    pub marks: *const cui_text_mark,
    pub mark_count: c_int,
}
impl Default for cui_code_editor_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_code_opts {
    pub _reservado: c_int,
    pub lang: *const c_char,
    pub title: *const c_char,
    pub line_numbers: bool,
    pub highlight_from: c_int,
    pub highlight_to: c_int,
    pub max_height: f32,
    pub size: f32,
    pub no_header: bool,
}
impl Default for cui_code_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_comment_opts {
    pub _reservado: c_int,
    pub time: *const c_char,
    pub depth: c_int,
    pub likes: *mut c_int,
    pub liked: *mut bool,
    pub edited: bool,
    pub badge: *const c_char,
}
impl Default for cui_comment_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_commit_graph_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub selected: *mut c_int,
}
impl Default for cui_commit_graph_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_compare_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub before_label: *const c_char,
    pub after_label: *const c_char,
    pub aspect: f32,
}
impl Default for cui_compare_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_composer_opts {
    pub _reservado: c_int,
    pub placeholder: *const c_char,
    pub busy: bool,
    pub attachments: *const *const c_char,
    pub attachment_count: c_int,
    pub removed: *mut c_int,
    pub models: *const cui_model,
    pub model_count: c_int,
    pub model: *mut c_int,
    pub max_lines: c_int,
    pub width: cui_size,
    pub mic: bool,
    pub recording: bool,
    pub levels: *const f32,
    pub level_count: c_int,
    pub record_seconds: f32,
}
impl Default for cui_composer_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_confirm_opts {
    pub _reservado: c_int,
    pub confirm_label: *const c_char,
    pub icon: *const c_char,
    pub variant: cui_button_variant,
    pub size: cui_control_size,
    pub timeout: f32,
}
impl Default for cui_confirm_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_confirm_popover_opts {
    pub _reservado: c_int,
    pub title: *const c_char,
    pub description: *const c_char,
    pub confirm_label: *const c_char,
    pub cancel_label: *const c_char,
    pub danger: bool,
    pub placement: cui_placement,
}
impl Default for cui_confirm_popover_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_context_opts {
    pub _reservado: c_int,
    pub parts: *const cui_viz_item,
    pub part_count: c_int,
    pub unit: *const c_char,
}
impl Default for cui_context_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_countdown_opts {
    pub _reservado: c_int,
    pub hide_days: bool,
    pub compact: bool,
}
impl Default for cui_countdown_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_counter_opts {
    pub _reservado: c_int,
    pub format: *const c_char,
    pub size: f32,
    pub font: cui_font,
    pub color: cui_color,
    pub group_thousands: bool,
}
impl Default for cui_counter_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_coverage_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub low: f32,
    pub high: f32,
    pub plain: bool,
}
impl Default for cui_coverage_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_cropper_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: cui_size,
    pub aspect: f32,
    pub round: bool,
    pub min_size: f32,
}
impl Default for cui_cropper_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_curve_opts {
    pub _reservado: c_int,
    pub x_min: f32,
    pub x_max: f32,
    pub y_min: f32,
    pub y_max: f32,
    pub width: cui_size,
    pub height: f32,
    pub x_format: *const c_char,
    pub y_format: *const c_char,
    pub x_label: *const c_char,
    pub y_label: *const c_char,
    pub selected: *mut c_int,
    pub snap: bool,
    pub show_playhead: bool,
    pub playhead: f32,
}
impl Default for cui_curve_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_date_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub placeholder: *const c_char,
    pub width: cui_size,
}
impl Default for cui_date_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_date_range_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub placeholder: *const c_char,
    pub width: cui_size,
    pub no_presets: bool,
}
impl Default for cui_date_range_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_dialog_opts {
    pub _reservado: c_int,
    pub description: *const c_char,
    pub width: f32,
    pub no_close_button: bool,
    pub persistent: bool,
    pub draggable: bool,
    pub resizable: bool,
}
impl Default for cui_dialog_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_diff_opts {
    pub _reservado: c_int,
    pub mode: cui_diff_mode,
    pub language: *const c_char,
    pub old_title: *const c_char,
    pub new_title: *const c_char,
    pub current: *mut c_int,
    pub context: c_int,
    pub no_fold: bool,
    pub ignore_eol: bool,
    pub split_min_width: f32,
    pub width: cui_size,
    pub height: f32,
    pub size: f32,
}
impl Default for cui_diff_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_doc_tabs_opts {
    pub _reservado: c_int,
    pub shortcuts: bool,
    pub no_close: bool,
    pub no_reorder: bool,
}
impl Default for cui_doc_tabs_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_dock_item_opts {
    pub _reservado: c_int,
    pub color: cui_color,
    pub running: bool,
    pub badge: c_int,
}
impl Default for cui_dock_item_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_dock_opts {
    pub _reservado: c_int,
    pub size: f32,
    pub magnify: f32,
}
impl Default for cui_dock_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_dock_panel_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub dirty: bool,
}
impl Default for cui_dock_panel_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_dockspace_opts {
    pub _reservado: c_int,
    pub layout: *const c_char,
    pub width: cui_size,
    pub height: cui_size,
    pub min_panel_width: f32,
    pub min_panel_height: f32,
    pub shortcuts: bool,
}
impl Default for cui_dockspace_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_dot_chart_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub x_min: f64,
    pub x_max: f64,
    pub x_units: cui_axis_units,
    pub x_format: *const c_char,
    pub x_step: f64,
    pub min: f32,
    pub max: f32,
    pub format: *const c_char,
    pub unit: *const c_char,
    pub pitch: f32,
    pub no_grid: bool,
    pub no_axis: bool,
    pub no_readout: bool,
    pub annotations: *const cui_chart_annotation,
    pub annotation_count: c_int,
    pub x_label: cui_axis_label_fn,
    pub x_label_user: *mut c_void,
    pub value_label: cui_axis_label_fn,
    pub value_label_user: *mut c_void,
}
impl Default for cui_dot_chart_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_dot_display_opts {
    pub _reservado: c_int,
    pub pitch: f32,
    pub color: cui_color,
    pub accent: bool,
    pub no_dim: bool,
    pub marquee: bool,
    pub align: cui_text_align,
    pub width: cui_size,
}
impl Default for cui_dot_display_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_dropzone_opts {
    pub _reservado: c_int,
    pub title: *const c_char,
    pub description: *const c_char,
    pub icon: *const c_char,
    pub accept: *const c_char,
    pub height: f32,
    pub width: cui_size,
    pub compact: bool,
}
impl Default for cui_dropzone_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_emoji_picker_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub size: f32,
    pub recent: *mut c_char,
    pub recent_cap: usize,
    pub tone: *mut c_int,
    pub placeholder: *const c_char,
    pub empty_text: *const c_char,
    pub hint: *const c_char,
    pub group_names: *const *const c_char,
    pub no_search: bool,
    pub no_preview: bool,
    pub no_tone: bool,
}
impl Default for cui_emoji_picker_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_empty_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub description: *const c_char,
    pub action: *const c_char,
}
impl Default for cui_empty_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_event_track_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub step: f64,
    pub units: cui_axis_units,
    pub format: *const c_char,
    pub label_step: f64,
    pub selected: *mut c_int,
    pub no_add: bool,
    pub no_remove: bool,
    pub no_axis: bool,
    pub label: cui_axis_label_fn,
    pub label_user: *mut c_void,
}
impl Default for cui_event_track_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_expandable_card_opts {
    pub _reservado: c_int,
    pub description: *const c_char,
    pub icon: *const c_char,
    pub badge: *const c_char,
    pub badge_tone: cui_tone,
}
impl Default for cui_expandable_card_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_expandable_text_opts {
    pub _reservado: c_int,
    pub lines: c_int,
    pub size: f32,
    pub color: cui_color,
    pub fade_to: cui_color,
}
impl Default for cui_expandable_text_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_fader_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub format: *const c_char,
    pub unit: *const c_char,
    pub length: f32,
    pub horizontal: bool,
    pub step: f32,
    pub reset: f32,
    pub ticks: *const f32,
    pub tick_count: c_int,
    pub meter: *const f32,
    pub meter_channels: c_int,
    pub hide_value: bool,
    pub disabled: bool,
}
impl Default for cui_fader_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_feature_flags_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
}
impl Default for cui_feature_flags_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_file_browser_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: cui_size,
    pub filter: *const c_char,
    pub folders_only: bool,
    pub hidden: bool,
    pub no_places: bool,
    pub places: *const *const c_char,
    pub place_count: c_int,
    pub list: cui_file_list_fn,
    pub list_user: *mut c_void,
    pub max_entries: c_int,
}
impl Default for cui_file_browser_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_file_dialog_opts {
    pub kind: cui_file_dialog_kind,
    pub title: *const c_char,
    pub filter_name: *const c_char,
    pub filter: *const c_char,
    pub default_name: *const c_char,
}
impl Default for cui_file_dialog_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_file_picker_opts {
    pub _reservado: c_int,
    pub title: *const c_char,
    pub save: bool,
    pub folders: bool,
    pub start: *const c_char,
    pub name: *const c_char,
    pub filter: *const c_char,
    pub filter_label: *const c_char,
    pub list: cui_file_list_fn,
    pub list_user: *mut c_void,
}
impl Default for cui_file_picker_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_flame_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub row_height: f32,
    pub min_range: f64,
    pub colors: *const cui_color,
    pub color_count: c_int,
    pub clock_epoch: f64,
    pub utc: bool,
}
impl Default for cui_flame_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_format_bar_opts {
    pub _reservado: c_int,
    pub styles: *const cui_text_style,
    pub style_count: c_int,
    pub colors: *const cui_tone,
    pub color_count: c_int,
    pub footer: *const c_char,
    pub footer_keys: *const c_char,
    pub delete_question: *const c_char,
    pub no_delete: bool,
    pub no_more: bool,
}
impl Default for cui_format_bar_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_funnel_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub format: *const c_char,
    pub color: cui_color,
}
impl Default for cui_funnel_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_gantt_opts {
    pub _reservado: c_int,
    pub day_width: f32,
    pub row_height: f32,
    pub height: cui_size,
    pub today: c_int,
    pub read_only: bool,
    pub plain: bool,
}
impl Default for cui_gantt_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_gradient_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub selected: *mut c_int,
}
impl Default for cui_gradient_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_gradient_slider_opts {
    pub _reservado: c_int,
    pub track: cui_gradient_track,
    pub stops: *const cui_gradient_stop,
    pub stop_count: c_int,
    pub color: cui_color,
    pub color_out: *mut cui_color,
    pub step: f32,
    pub format: *const c_char,
    pub value: *const c_char,
    pub swatch: bool,
    pub tool: *const c_char,
    pub tool_tooltip: *const c_char,
    pub tool_on: bool,
    pub plain: bool,
    pub disabled: bool,
}
impl Default for cui_gradient_slider_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_gradient_text_opts {
    pub _reservado: c_int,
    pub font: cui_font,
    pub size: f32,
    pub from: cui_color,
    pub to: cui_color,
    pub animate: bool,
    pub width: cui_size,
}
impl Default for cui_gradient_text_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_graph_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub top_down: bool,
    pub selected: *mut c_int,
    pub plain: bool,
}
impl Default for cui_graph_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_grid_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: cui_size,
    pub row_height: f32,
    pub selected: *mut bool,
    pub sort: *mut cui_table_sort,
    pub striped: bool,
    pub cursor: *mut c_int,
    pub hide_checkboxes: bool,
    pub anchor: *mut c_int,
}
impl Default for cui_grid_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_heatmap_opts {
    pub _reservado: c_int,
    pub row_labels: *const *const c_char,
    pub col_labels: *const *const c_char,
    pub cell: f32,
    pub min: f32,
    pub max: f32,
    pub color: cui_color,
    pub format: *const c_char,
    pub width: cui_size,
}
impl Default for cui_heatmap_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_hex_view_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub base: u64,
    pub bytes_per_row: c_int,
    pub ranges: *const cui_hex_range,
    pub range_count: c_int,
    pub edit: *mut u8,
    pub no_ascii: bool,
    pub no_header: bool,
    pub size: f32,
}
impl Default for cui_hex_view_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_histogram_opts {
    pub _reservado: c_int,
    pub height: f32,
    pub format: *const c_char,
}
impl Default for cui_histogram_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_hold_opts {
    pub _reservado: c_int,
    pub duration: f32,
    pub icon: *const c_char,
    pub variant: cui_button_variant,
}
impl Default for cui_hold_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_hover_card_opts {
    pub _reservado: c_int,
    pub placement: cui_placement,
    pub width: f32,
    pub delay: f32,
}
impl Default for cui_hover_card_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_image_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: cui_size,
    pub radius: f32,
    pub tint: cui_color,
}
impl Default for cui_image_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_image_viewer_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: cui_size,
    pub max_zoom: f32,
    pub no_toolbar: bool,
    pub checkerboard: bool,
}
impl Default for cui_image_viewer_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_inline_edit_opts {
    pub _reservado: c_int,
    pub font: cui_font,
    pub size: f32,
    pub placeholder: *const c_char,
    pub width: cui_size,
}
impl Default for cui_inline_edit_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_input_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub placeholder: *const c_char,
    pub icon: *const c_char,
    pub hint: *const c_char,
    pub error: *const c_char,
    pub password: bool,
    pub disabled: bool,
    pub clearable: bool,
    pub autofocus: bool,
    pub read_only: bool,
    pub size: cui_control_size,
    pub width: cui_size,
    pub height: f32,
    pub prefix: *const c_char,
    pub suffix: *const c_char,
    pub badge: *const c_char,
    pub badge_tone: cui_tone,
}
impl Default for cui_input_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_inspector_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub label_width: f32,
}
impl Default for cui_inspector_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_json_opts {
    pub _reservado: c_int,
    pub expand_depth: c_int,
    pub max_height: f32,
    pub max_nodes: c_int,
    pub plain: bool,
}
impl Default for cui_json_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_kanban_column_opts {
    pub _reservado: c_int,
    pub dot: cui_color,
    pub limit: c_int,
    pub width: f32,
}
impl Default for cui_kanban_column_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_keymap_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub categories: *const *const c_char,
    pub category_count: c_int,
    pub mods: *mut c_int,
    pub no_function_row: bool,
}
impl Default for cui_keymap_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_knob_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub format: *const c_char,
    pub unit: *const c_char,
    pub size: f32,
    pub step: f32,
    pub reset: f32,
    pub bipolar: bool,
    pub log_scale: bool,
    pub hide_value: bool,
    pub disabled: bool,
    pub color: cui_color,
}
impl Default for cui_knob_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_kv_editor_opts {
    pub _reservado: c_int,
    pub key_placeholder: *const c_char,
    pub value_placeholder: *const c_char,
    pub no_toggles: bool,
    pub no_secrets: bool,
    pub read_only: bool,
    pub width: cui_size,
}
impl Default for cui_kv_editor_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_level_meter_opts {
    pub _reservado: c_int,
    pub min_db: f32,
    pub max_db: f32,
    pub length: f32,
    pub thickness: f32,
    pub horizontal: bool,
    pub scale: bool,
    pub segmented: bool,
    pub hold: f32,
    pub decay: f32,
}
impl Default for cui_level_meter_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_list_item_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub subtitle: *const c_char,
    pub trailing: *const c_char,
    pub selected: bool,
    pub avatar: *const c_char,
}
impl Default for cui_list_item_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_live_cursors_opts {
    pub _reservado: c_int,
    pub view: *const cui_node_view,
    pub no_glide: bool,
}
impl Default for cui_live_cursors_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_loader_opts {
    pub _reservado: c_int,
    pub style: cui_loader_style,
    pub size: f32,
    pub color: cui_color,
}
impl Default for cui_loader_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_log_view_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub timestamps: bool,
    pub no_toolbar: bool,
    pub size: f32,
}
impl Default for cui_log_view_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_markdown_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub fit_content: bool,
    pub length: c_int,
    pub size: f32,
    pub color: cui_color,
    pub streaming: bool,
    pub compact: bool,
}
impl Default for cui_markdown_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_menu_bar_menu_opts {
    pub _reservado: c_int,
    pub mnemonic: c_char,
    pub width: f32,
    pub disabled: bool,
}
impl Default for cui_menu_bar_menu_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_menu_bar_opts {
    pub _reservado: c_int,
    pub no_border: bool,
}
impl Default for cui_menu_bar_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_menu_item_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub shortcut: *const c_char,
    pub danger: bool,
    pub disabled: bool,
    pub checked: bool,
    pub font: cui_font,
    pub text_size: f32,
}
impl Default for cui_menu_item_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_menu_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub variant: cui_button_variant,
    pub placement: cui_placement,
    pub width: f32,
    pub icon_only: bool,
}
impl Default for cui_menu_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_metric_opts {
    pub _reservado: c_int,
    pub delta: f32,
    pub delta_label: *const c_char,
    pub spark: *const f32,
    pub spark_count: c_int,
    pub icon: *const c_char,
    pub width: cui_size,
    pub lower_is_better: bool,
    pub color: cui_color,
}
impl Default for cui_metric_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_model_picker_opts {
    pub _reservado: c_int,
    pub ghost: bool,
    pub placement: cui_placement,
}
impl Default for cui_model_picker_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_money_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub symbol: *const c_char,
    pub code: *const c_char,
    pub decimals: c_int,
    pub width: cui_size,
    pub hint: *const c_char,
}
impl Default for cui_money_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_month_opts {
    pub _reservado: c_int,
    pub selected: *mut cui_date,
    pub first_weekday: c_int,
    pub cell_height: f32,
    pub month_names: *const *const c_char,
    pub day_names: *const *const c_char,
    pub hour12: bool,
    pub today: cui_date,
    pub movable: bool,
}
impl Default for cui_month_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_multi_select_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub placeholder: *const c_char,
    pub icons: *const *const c_char,
    pub searchable: bool,
    pub max_chips: c_int,
    pub width: cui_size,
}
impl Default for cui_multi_select_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_nav_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub badge: *const c_char,
    pub selected: bool,
    pub group: *const c_char,
}
impl Default for cui_nav_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_node_editor_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: cui_size,
    pub min_zoom: f32,
    pub max_zoom: f32,
    pub no_grid: bool,
    pub minimap: bool,
    pub plain: bool,
}
impl Default for cui_node_editor_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_node_opts {
    pub _reservado: c_int,
    pub width: f32,
    pub icon: *const c_char,
}
impl Default for cui_node_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_now_playing_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub compact: bool,
}
impl Default for cui_now_playing_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_number_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub step: f64,
    pub decimals: c_int,
    pub disabled: bool,
    pub width: cui_size,
    pub suffix: *const c_char,
}
impl Default for cui_number_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_option_action_opts {
    pub _reservado: c_int,
    pub tooltip: *const c_char,
    pub action_on: bool,
    pub action_disabled: bool,
    pub value: *const c_char,
    pub plain: bool,
}
impl Default for cui_option_action_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_palette_strip_opts {
    pub _reservado: c_int,
    pub seed: *mut u32,
    pub value: *const c_char,
    pub no_shuffle: bool,
    pub height: f32,
    pub plain: bool,
}
impl Default for cui_palette_strip_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_path_bar_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub text: *const c_char,
    pub placeholder: *const c_char,
    pub size: cui_control_size,
    pub width: cui_size,
    pub menus: bool,
    pub no_edit: bool,
}
impl Default for cui_path_bar_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_pattern_meter_opts {
    pub _reservado: c_int,
    pub total: f32,
    pub label: *const c_char,
    pub unit: *const c_char,
    pub format: *const c_char,
    pub free_label: *const c_char,
    pub grayscale: bool,
    pub no_legend: bool,
    pub height: f32,
    pub width: cui_size,
}
impl Default for cui_pattern_meter_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_pin_opts {
    pub _reservado: c_int,
    pub r#type: c_int,
}
impl Default for cui_pin_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_pipeline_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub selected: *mut c_int,
}
impl Default for cui_pipeline_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_popover_opts {
    pub _reservado: c_int,
    pub placement: cui_placement,
    pub width: f32,
    pub pad: f32,
    pub gap: f32,
}
impl Default for cui_popover_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_presence_pill_opts {
    pub _reservado: c_int,
    pub size: f32,
    pub max_visible: c_int,
}
impl Default for cui_presence_pill_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_problems_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub no_toolbar: bool,
}
impl Default for cui_problems_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_progress_opts {
    pub _reservado: c_int,
    pub indeterminate: bool,
    pub tone: cui_tone,
    pub height: f32,
    pub label: *const c_char,
    pub show_value: bool,
    pub width: cui_size,
    pub dither: bool,
}
impl Default for cui_progress_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_prompt_suggestions_opts {
    pub _reservado: c_int,
    pub columns: c_int,
}
impl Default for cui_prompt_suggestions_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_prop_opts {
    pub _reservado: c_int,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub format: *const c_char,
    pub suffix: *const c_char,
    pub placeholder: *const c_char,
    pub tooltip: *const c_char,
    pub disabled: bool,
    pub checkbox: bool,
}
impl Default for cui_prop_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_query_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub max_depth: c_int,
    pub read_only: bool,
}
impl Default for cui_query_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_radar_opts {
    pub _reservado: c_int,
    pub size: f32,
    pub max: f32,
    pub format: *const c_char,
    pub no_legend: bool,
}
impl Default for cui_radar_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_radial_gauge_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub format: *const c_char,
    pub unit: *const c_char,
    pub size: f32,
    pub sweep: f32,
    pub bands: *const cui_gauge_band,
    pub band_count: c_int,
    pub ticks: c_int,
    pub target: f32,
    pub show_target: bool,
    pub no_needle: bool,
    pub style: cui_gauge_style,
    pub detail: *const c_char,
    pub color: cui_color,
}
impl Default for cui_radial_gauge_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_radio_cards_opts {
    pub _reservado: c_int,
    pub columns: c_int,
}
impl Default for cui_radio_cards_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_ratio_slider_opts {
    pub _reservado: c_int,
    pub tone: cui_tone,
    pub step: f32,
    pub height: f32,
    pub width: cui_size,
    pub disabled: bool,
}
impl Default for cui_ratio_slider_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_readout_opts {
    pub _reservado: c_int,
    pub unit: *const c_char,
    pub detail: *const c_char,
    pub size: cui_control_size,
    pub tone: cui_tone,
    pub accent: bool,
    pub align: cui_text_align,
    pub width: cui_size,
}
impl Default for cui_readout_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_reasoning_opts {
    pub _reservado: c_int,
    pub thinking: bool,
    pub seconds: f32,
    pub title: *const c_char,
}
impl Default for cui_reasoning_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_regex_tester_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub flags: *mut c_int,
}
impl Default for cui_regex_tester_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_request_bar_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub loading: bool,
    pub placeholder: *const c_char,
}
impl Default for cui_request_bar_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_response_actions_opts {
    pub _reservado: c_int,
    pub copy_text: *const c_char,
    pub vote: *mut c_int,
    pub no_regenerate: bool,
    pub no_share: bool,
}
impl Default for cui_response_actions_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_result_card_opts {
    pub _reservado: c_int,
    pub caption: *const c_char,
    pub badge: *const c_char,
    pub badge_tone: cui_tone,
    pub image_w: c_int,
    pub image_h: c_int,
    pub width: cui_size,
    pub aspect: f32,
}
impl Default for cui_result_card_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_rings_opts {
    pub _reservado: c_int,
    pub size: f32,
    pub thickness: f32,
    pub center: *const c_char,
    pub caption: *const c_char,
    pub legend: bool,
}
impl Default for cui_rings_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_ruler_opts {
    pub _reservado: c_int,
    pub step: f32,
    pub major_every: c_int,
    pub spacing: f32,
    pub format: *const c_char,
    pub unit: *const c_char,
    pub width: cui_size,
}
impl Default for cui_ruler_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_sankey_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub format: *const c_char,
    pub node_width: f32,
    pub node_colors: *const cui_color,
}
impl Default for cui_sankey_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_scatter_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub x_label: *const c_char,
    pub y_label: *const c_char,
    pub x_format: *const c_char,
    pub y_format: *const c_char,
    pub no_legend: bool,
}
impl Default for cui_scatter_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_schedule_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub now: i64,
    pub utc: bool,
    pub next_count: c_int,
}
impl Default for cui_schedule_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_scroll_opts {
    pub _reservado: c_int,
    pub id: *const c_char,
    pub width: cui_size,
    pub height: cui_size,
    pub horizontal: bool,
    pub pad: f32,
    pub gap: f32,
    pub fade_edges: bool,
    pub fade_color: cui_color,
}
impl Default for cui_scroll_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_scrub_opts {
    pub _reservado: c_int,
    pub step: f32,
    pub format: *const c_char,
    pub suffix: *const c_char,
    pub icon: *const c_char,
    pub width: cui_size,
}
impl Default for cui_scrub_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_seed_field_opts {
    pub _reservado: c_int,
    pub value: *const c_char,
    pub random_text: *const c_char,
    pub fixed_text: *const c_char,
    pub plain: bool,
}
impl Default for cui_seed_field_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_segmented_opts {
    pub _reservado: c_int,
    pub size: cui_control_size,
    pub full_width: bool,
    pub icons: *const *const c_char,
}
impl Default for cui_segmented_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_select_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub placeholder: *const c_char,
    pub icons: *const *const c_char,
    pub searchable: bool,
    pub disabled: bool,
    pub width: cui_size,
}
impl Default for cui_select_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_selection_bar_opts {
    pub _reservado: c_int,
    pub selected: *mut bool,
    pub item_count: c_int,
    pub count_format: *const c_char,
    pub anchor: cui_id,
    pub no_escape: bool,
}
impl Default for cui_selection_bar_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_selection_ring_opts {
    pub _reservado: c_int,
    pub name: *const c_char,
    pub radius: f32,
}
impl Default for cui_selection_ring_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_sheet_opts {
    pub _reservado: c_int,
    pub side: cui_side,
    pub size: f32,
    pub description: *const c_char,
}
impl Default for cui_sheet_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_shortcut_recorder_opts {
    pub _reservado: c_int,
    pub placeholder: *const c_char,
    pub width: cui_size,
}
impl Default for cui_shortcut_recorder_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_signature_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub placeholder: *const c_char,
    pub ink: cui_color,
}
impl Default for cui_signature_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_skeleton_group_opts {
    pub _reservado: c_int,
    pub dither: bool,
    pub width: cui_size,
    pub gap: f32,
}
impl Default for cui_skeleton_group_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_slider_opts {
    pub _reservado: c_int,
    pub step: f32,
    pub show_value: bool,
    pub format: *const c_char,
    pub disabled: bool,
    pub width: cui_size,
}
impl Default for cui_slider_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_speed_dial_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub placement: cui_placement,
    pub tooltip: *const c_char,
}
impl Default for cui_speed_dial_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_spinner_opts {
    pub _reservado: c_int,
    pub style: cui_spinner_style,
    pub color: cui_color,
    pub track: cui_color,
}
impl Default for cui_spinner_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_split_bar_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub format: *const c_char,
    pub no_legend: bool,
}
impl Default for cui_split_bar_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_split_button_opts {
    pub _reservado: c_int,
    pub variant: cui_button_variant,
    pub size: cui_control_size,
    pub icon: *const c_char,
    pub item_icons: *const *const c_char,
    pub disabled: bool,
}
impl Default for cui_split_button_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_split_opts {
    pub _reservado: c_int,
    pub vertical: bool,
    pub min_first: f32,
    pub min_second: f32,
    pub width: cui_size,
    pub height: cui_size,
}
impl Default for cui_split_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_spotlight_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: cui_size,
    pub pad: f32,
    pub gap: f32,
    pub color: cui_color,
    pub beam: bool,
}
impl Default for cui_spotlight_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_stack_trace_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub title: *const c_char,
    pub message: *const c_char,
    pub lang: *const c_char,
}
impl Default for cui_stack_trace_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_status_bar_opts {
    pub _reservado: c_int,
    pub no_border: bool,
}
impl Default for cui_status_bar_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_status_button_opts {
    pub _reservado: c_int,
    pub busy_label: *const c_char,
    pub success_label: *const c_char,
    pub error_label: *const c_char,
    pub icon: *const c_char,
    pub variant: cui_button_variant,
    pub size: cui_control_size,
}
impl Default for cui_status_button_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_status_item_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub tone: cui_tone,
    pub tooltip: *const c_char,
    pub disabled: bool,
}
impl Default for cui_status_item_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_status_progress_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub indeterminate: bool,
    pub width: f32,
}
impl Default for cui_status_progress_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_status_spinner_opts {
    pub _reservado: c_int,
    pub size: f32,
    pub color: cui_color,
    pub keep: bool,
}
impl Default for cui_status_spinner_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_status_tag_opts {
    pub _reservado: c_int,
    pub size: cui_control_size,
    pub removable: bool,
    pub icon: *const c_char,
    pub tone: cui_tone,
    pub id: *const c_char,
}
impl Default for cui_status_tag_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_step_slider_opts {
    pub _reservado: c_int,
    pub labels: *const *const c_char,
    pub format: *const c_char,
    pub value: *const c_char,
    pub tool: *const c_char,
    pub tool_tooltip: *const c_char,
    pub tool_on: bool,
    pub plain: bool,
    pub disabled: bool,
}
impl Default for cui_step_slider_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tab_bar_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub labels_on_selected_only: bool,
}
impl Default for cui_tab_bar_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_table_group_row_opts {
    pub _reservado: c_int,
    pub disabled: bool,
}
impl Default for cui_table_group_row_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_table_opts {
    pub _reservado: c_int,
    pub sort: *mut cui_table_sort,
    pub height: cui_size,
    pub striped: bool,
    pub compact: bool,
    pub selectable: bool,
    pub plain: bool,
}
impl Default for cui_table_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tabs_opts {
    pub _reservado: c_int,
    pub variant: cui_tabs_variant,
    pub icons: *const *const c_char,
    pub full_width: bool,
    pub badges: *const *const c_char,
    pub size: cui_control_size,
}
impl Default for cui_tabs_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tag_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub placeholder: *const c_char,
    pub max_tags: c_int,
    pub width: cui_size,
}
impl Default for cui_tag_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_terminal_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub size: f32,
    pub prompt: *const c_char,
    pub no_input: bool,
}
impl Default for cui_terminal_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_test_explorer_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
}
impl Default for cui_test_explorer_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_text_fx_opts {
    pub _reservado: c_int,
    pub font: cui_font,
    pub size: f32,
    pub color: cui_color,
    pub width: cui_size,
    pub nowrap: bool,
    pub speed: f32,
    pub delay: f32,
    pub caret: bool,
}
impl Default for cui_text_fx_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_text_opts {
    pub _reservado: c_int,
    pub font: cui_font,
    pub size: f32,
    pub color: cui_color,
    pub align: cui_text_align,
    pub nowrap: bool,
    pub tabular: bool,
    pub selectable: bool,
    pub width: cui_size,
    pub line_height: f32,
    pub direction: cui_direction,
}
impl Default for cui_text_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_ticker_opts {
    pub _reservado: c_int,
    pub speed: f32,
    pub height: f32,
}
impl Default for cui_ticker_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tile_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub detail: *const c_char,
    pub color: cui_color,
    pub width: cui_size,
    pub wide: bool,
}
impl Default for cui_tile_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_time_histogram_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub utc: bool,
}
impl Default for cui_time_histogram_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_time_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub twelve_hour: bool,
    pub minute_step: c_int,
    pub width: cui_size,
}
impl Default for cui_time_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_timeline_editor_opts {
    pub _reservado: c_int,
    pub start: f32,
    pub end: f32,
    pub fps: f32,
    pub ruler: c_int,
    pub view: *mut cui_timeline_view,
    pub r#in: *mut f32,
    pub out: *mut f32,
    pub current_track: *mut c_int,
    pub current_key: *mut c_int,
    pub width: cui_size,
    pub height: f32,
    pub row_height: f32,
    pub track_width: f32,
    pub toggles: bool,
    pub free_drag: bool,
}
impl Default for cui_timeline_editor_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_timeline_opts {
    pub _reservado: c_int,
    pub time: *const c_char,
    pub description: *const c_char,
    pub icon: *const c_char,
    pub tone: cui_tone,
    pub last: bool,
}
impl Default for cui_timeline_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_title_bar_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub title: *const c_char,
    pub no_border: bool,
    pub no_window_buttons: bool,
}
impl Default for cui_title_bar_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_toast_opts {
    pub _reservado: c_int,
    pub description: *const c_char,
    pub tone: cui_tone,
    pub duration: f32,
    pub action: *const c_char,
    pub show_timer: bool,
}
impl Default for cui_toast_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_toggle_group_opts {
    pub _reservado: c_int,
    pub icons: *const *const c_char,
    pub exclusive: bool,
    pub icon_only: bool,
    pub size: cui_control_size,
}
impl Default for cui_toggle_group_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tool_call_opts {
    pub _reservado: c_int,
    pub status: cui_task_status,
    pub icon: *const c_char,
    pub detail: *const c_char,
    pub input: *const c_char,
    pub output: *const c_char,
    pub seconds: f32,
}
impl Default for cui_tool_call_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tool_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub tooltip: *const c_char,
    pub shortcut: *const c_char,
    pub toggle: *mut bool,
    pub disabled: bool,
    pub tone: cui_tone,
    pub flyout: bool,
}
impl Default for cui_tool_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_toolbar_opts {
    pub _reservado: c_int,
    pub no_border: bool,
    pub style: cui_toolbar_style,
}
impl Default for cui_toolbar_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_toolbar_radio_opts {
    pub _reservado: c_int,
    pub labels: *const *const c_char,
}
impl Default for cui_toolbar_radio_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tour_opts {
    pub _reservado: c_int,
    pub width: f32,
    pub padding: f32,
    pub block_target: bool,
    pub next_label: *const c_char,
    pub back_label: *const c_char,
    pub done_label: *const c_char,
    pub count_format: *const c_char,
}
impl Default for cui_tour_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_trace_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub row_height: f32,
    pub markers: *const cui_trace_marker,
    pub marker_count: c_int,
    pub links: *const cui_trace_link,
    pub link_count: c_int,
    pub colors: *const cui_color,
    pub color_count: c_int,
    pub clock_epoch: f64,
    pub utc: bool,
    pub gutter_width: f32,
}
impl Default for cui_trace_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tree_opts {
    pub _reservado: c_int,
    pub icon: *const c_char,
    pub leaf: bool,
    pub selected: bool,
}
impl Default for cui_tree_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tree_table_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: cui_size,
    pub row_height: f32,
    pub root: c_int,
    pub sort: *mut cui_table_sort,
    pub cursor: *mut c_int,
    pub guides: bool,
    pub label: Option<unsafe extern "C" fn(*mut c_void, c_int) -> *const c_char>,
    pub user: *mut c_void,
    pub draggable: bool,
    pub can_drop: Option<unsafe extern "C" fn(*mut c_void, c_int, c_int) -> bool>,
}
impl Default for cui_tree_table_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_treemap_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub format: *const c_char,
    pub selected: *mut c_int,
}
impl Default for cui_treemap_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_uptime_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub last_day: cui_date,
}
impl Default for cui_uptime_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_user_menu_opts {
    pub _reservado: c_int,
    pub detail: *const c_char,
    pub status: *const c_char,
    pub avatar: cui_texture,
    pub compact: bool,
    pub placement: cui_placement,
    pub width: f32,
}
impl Default for cui_user_menu_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_veil_opts {
    pub _reservado: c_int,
    pub label: *const c_char,
    pub hint: *const c_char,
    pub toggle: bool,
    pub radius: f32,
    pub color: cui_color,
    pub width: cui_size,
}
impl Default for cui_veil_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_voice_note_opts {
    pub _reservado: c_int,
    pub mine: bool,
    pub width: cui_size,
}
impl Default for cui_voice_note_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_voice_orb_opts {
    pub _reservado: c_int,
    pub size: f32,
    pub color: cui_color,
}
impl Default for cui_voice_orb_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_voice_session_opts {
    pub _reservado: c_int,
    pub owners: *const u8,
    pub label: *const c_char,
    pub transcript: *const c_char,
    pub upcoming: *const c_char,
    pub speaker: cui_voice_owner,
    pub you: *const c_char,
    pub assistant: *const c_char,
    pub muted: *mut bool,
    pub no_end: bool,
    pub width: cui_size,
}
impl Default for cui_voice_session_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_voice_wave_opts {
    pub _reservado: c_int,
    pub clip: bool,
    pub progress: *mut f32,
    pub owners: *const u8,
    pub owner: cui_voice_owner,
    pub color: cui_color,
    pub pitch: f32,
    pub step: f32,
    pub width: cui_size,
}
impl Default for cui_voice_wave_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_waffle_opts {
    pub _reservado: c_int,
    pub cell: f32,
    pub columns: c_int,
    pub rows: c_int,
    pub format: *const c_char,
}
impl Default for cui_waffle_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_waterfall_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub selected: *mut c_int,
    pub dom_loaded: f64,
    pub loaded: f64,
}
impl Default for cui_waterfall_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_waveform_opts {
    pub _reservado: c_int,
    pub width: cui_size,
    pub height: f32,
    pub bar: f32,
    pub gap: f32,
    pub color: cui_color,
}
impl Default for cui_waveform_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_week_opts {
    pub _reservado: c_int,
    pub start_hour: f32,
    pub end_hour: f32,
    pub hour_height: f32,
    pub height: cui_size,
    pub read_only: bool,
    pub plain: bool,
}
impl Default for cui_week_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_wheel_opts {
    pub _reservado: c_int,
    pub rows: c_int,
    pub width: cui_size,
    pub r#loop: bool,
    pub join_left: bool,
    pub join_right: bool,
}
impl Default for cui_wheel_opts {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_allocator {
    pub alloc: Option<unsafe extern "C" fn(usize, *mut c_void) -> *mut c_void>,
    pub realloc: Option<unsafe extern "C" fn(*mut c_void, usize, *mut c_void) -> *mut c_void>,
    pub free: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    pub user: *mut c_void,
}
impl Default for cui_allocator {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_api_endpoint {
    pub method: *const c_char,
    pub path: *const c_char,
    pub summary: *const c_char,
    pub tag: *const c_char,
    pub deprecated: bool,
    pub params: *const cui_api_param,
    pub param_count: c_int,
}
impl Default for cui_api_endpoint {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_api_explorer_result {
    pub selected: c_int,
    pub try_it: c_int,
}
impl Default for cui_api_explorer_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_api_param {
    pub name: *const c_char,
    pub r#in: *const c_char,
    pub r#type: *const c_char,
    pub required: bool,
    pub description: *const c_char,
}
impl Default for cui_api_param {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_app_desc {
    pub title: *const c_char,
    pub width: c_int,
    pub height: c_int,
    pub min_width: c_int,
    pub min_height: c_int,
    pub fixed_size: bool,
    pub continuous: bool,
    pub no_vsync: bool,
    pub hidden: bool,
    pub renderer: cui_renderer_kind,
    pub theme: cui_theme_mode,
    pub accent: cui_accent,
    pub follow_system_theme: bool,
    pub app_id: *const c_char,
    pub placement: *const cui_window_placement,
    pub custom_title_bar: bool,
    pub load_system_cjk: bool,
    pub fullscreen: bool,
}
impl Default for cui_app_desc {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_aspect {
    pub w: c_int,
    pub h: c_int,
    pub label: *const c_char,
}
impl Default for cui_aspect {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_blame_commit {
    pub hash: *const c_char,
    pub author: *const c_char,
    pub summary: *const c_char,
    pub time: i64,
}
impl Default for cui_blame_commit {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_blame_result {
    pub clicked: c_int,
    pub hovered: c_int,
}
impl Default for cui_blame_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_board_target {
    pub item: c_int,
    pub link: c_int,
    pub x: f32,
    pub y: f32,
}
impl Default for cui_board_target {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_cal_event {
    pub title: *const c_char,
    pub detail: *const c_char,
    pub day: c_int,
    pub start: f32,
    pub end: f32,
    pub tone: cui_tone,
}
impl Default for cui_cal_event {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_candle {
    pub open: f32,
    pub high: f32,
    pub low: f32,
    pub close: f32,
    pub volume: f32,
}
impl Default for cui_candle {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_canvas_result {
    pub rect: cui_rect,
    pub hovered: bool,
    pub pressed: bool,
    pub clicked: bool,
    pub mouse: cui_vec2,
}
impl Default for cui_canvas_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_canvas_toggle {
    pub icon: *const c_char,
    pub label: *const c_char,
    pub on: *mut bool,
}
impl Default for cui_canvas_toggle {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_chart_annotation {
    pub kind: cui_annotation_kind,
    pub x: f64,
    pub y: f64,
    pub label: *const c_char,
    pub detail: *const c_char,
    pub accent: bool,
    pub color: cui_color,
}
impl Default for cui_chart_annotation {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_check_step {
    pub title: *const c_char,
    pub description: *const c_char,
    pub action: *const c_char,
    pub done: bool,
}
impl Default for cui_check_step {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_choice {
    pub title: *const c_char,
    pub description: *const c_char,
    pub icon: *const c_char,
    pub badge: *const c_char,
}
impl Default for cui_choice {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_code_editor_result {
    pub changed: bool,
    pub refused: bool,
    pub focused: bool,
    pub cursor: c_int,
    pub anchor: c_int,
    pub line: c_int,
    pub column: c_int,
    pub line_count: c_int,
    pub length: c_int,
    pub bracket: c_int,
    pub bracket_match: c_int,
    pub find_matches: c_int,
    pub find_index: c_int,
}
impl Default for cui_code_editor_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}
impl Default for cui_color {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_command {
    pub title: *const c_char,
    pub icon: *const c_char,
    pub group: *const c_char,
    pub shortcut: *const c_char,
}
impl Default for cui_command {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_commit {
    pub hash: *const c_char,
    pub message: *const c_char,
    pub author: *const c_char,
    pub date: *const c_char,
    pub refs: *const c_char,
    pub parent: [c_int; 2],
}
impl Default for cui_commit {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_commit_graph_result {
    pub clicked: c_int,
    pub activated: c_int,
    pub hovered: c_int,
}
impl Default for cui_commit_graph_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_corners {
    pub tl: f32,
    pub tr: f32,
    pub br: f32,
    pub bl: f32,
}
impl Default for cui_corners {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_coverage_file {
    pub path: *const c_char,
    pub lines: c_int,
    pub lines_hit: c_int,
    pub branches: c_int,
    pub branches_hit: c_int,
    pub functions: c_int,
    pub functions_hit: c_int,
}
impl Default for cui_coverage_file {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_coverage_result {
    pub activated: c_int,
    pub lines: f32,
}
impl Default for cui_coverage_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_ctx_desc {
    pub renderer: cui_renderer_iface,
    pub allocator: cui_allocator,
    pub theme: cui_theme_mode,
    pub accent: cui_accent,
    pub no_default_fonts: bool,
    pub direction: cui_direction,
    pub load_system_cjk: bool,
}
impl Default for cui_ctx_desc {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_curve_key {
    pub x: f32,
    pub y: f32,
    pub in_dx: f32,
    pub in_dy: f32,
    pub out_dx: f32,
    pub out_dy: f32,
    pub mode: u8,
}
impl Default for cui_curve_key {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_curve_result {
    pub changed: bool,
    pub added: c_int,
    pub removed: c_int,
    pub selected: c_int,
    pub hovered: bool,
    pub hover_x: f32,
    pub hover_y: f32,
}
impl Default for cui_curve_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_date {
    pub year: c_int,
    pub month: c_int,
    pub day: c_int,
}
impl Default for cui_date {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_date_range {
    pub start: cui_date,
    pub end: cui_date,
}
impl Default for cui_date_range {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_diagnostic {
    pub severity: cui_severity,
    pub message: *const c_char,
    pub file: *const c_char,
    pub line: c_int,
    pub column: c_int,
    pub source: *const c_char,
    pub code: *const c_char,
}
impl Default for cui_diagnostic {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_diff_hunk {
    pub old_start: c_int,
    pub old_count: c_int,
    pub new_start: c_int,
    pub new_count: c_int,
}
impl Default for cui_diff_hunk {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_diff_range {
    pub start: c_int,
    pub length: c_int,
}
impl Default for cui_diff_range {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_diff_result {
    pub added: c_int,
    pub removed: c_int,
    pub changes: c_int,
    pub current: c_int,
    pub current_changed: bool,
    pub mode: cui_diff_mode,
    pub folds: c_int,
    pub hidden: c_int,
    pub recomputed: bool,
    pub approximate: bool,
}
impl Default for cui_diff_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_diff_row {
    pub kind: cui_diff_row_kind,
    pub old_line: c_int,
    pub new_line: c_int,
    pub change: c_int,
    pub hidden: c_int,
}
impl Default for cui_diff_row {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_diff_stats {
    pub added: c_int,
    pub removed: c_int,
    pub hunks: c_int,
    pub old_lines: c_int,
    pub new_lines: c_int,
    pub approximate: bool,
}
impl Default for cui_diff_stats {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_doc_tab {
    pub title: *const c_char,
    pub icon: *const c_char,
    pub tooltip: *const c_char,
    pub dirty: bool,
}
impl Default for cui_doc_tab {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_doc_tabs_result {
    pub changed: bool,
    pub close: c_int,
    pub move_from: c_int,
    pub move_to: c_int,
}
impl Default for cui_doc_tabs_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_dot_chart_result {
    pub hovered: c_int,
    pub x: f64,
    pub value: f32,
    pub clicked: bool,
}
impl Default for cui_dot_chart_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_dot_series {
    pub values: *const f32,
    pub name: *const c_char,
    pub accent: bool,
}
impl Default for cui_dot_series {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_draw_cmd {
    pub clip: cui_rect,
    pub texture: cui_texture,
    pub index_offset: u32,
    pub index_count: u32,
}
impl Default for cui_draw_cmd {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_draw_data {
    pub vertices: *const cui_vertex,
    pub vertex_count: c_int,
    pub indices: *const u32,
    pub index_count: c_int,
    pub commands: *const cui_draw_cmd,
    pub command_count: c_int,
    pub width_px: c_int,
    pub height_px: c_int,
    pub clear_color: cui_color,
    pub font_atlas: cui_texture,
    pub scroll_blits: *const cui_scroll_blit,
    pub scroll_blit_count: c_int,
}
impl Default for cui_draw_data {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_event_track_result {
    pub changed: bool,
    pub added: c_int,
    pub removed: c_int,
    pub selected: c_int,
    pub dragging: bool,
}
impl Default for cui_event_track_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_feature_flag {
    pub key: *const c_char,
    pub description: *const c_char,
    pub on: [bool; 8],
    pub rollout: [c_int; 8],
}
impl Default for cui_feature_flag {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_feature_flags_result {
    pub flag: c_int,
    pub env: c_int,
}
impl Default for cui_feature_flags_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_file_browser_result {
    pub picked: *const c_char,
    pub selected: *const c_char,
    pub navigated: bool,
    pub error: bool,
}
impl Default for cui_file_browser_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_file_entry {
    pub name: *const c_char,
    pub dir: bool,
    pub size: u64,
    pub modified: i64,
}
impl Default for cui_file_entry {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_filter_field {
    pub name: *const c_char,
    pub icon: *const c_char,
    pub options: *const *const c_char,
    pub option_count: c_int,
}
impl Default for cui_filter_field {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_flame_result {
    pub selection_changed: bool,
    pub view_changed: bool,
    pub hovered: c_int,
    pub zoomed: c_int,
    pub has_hover_time: bool,
    pub hover_time: f64,
}
impl Default for cui_flame_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_flame_span {
    pub name: *const c_char,
    pub start: f64,
    pub end: f64,
    pub depth: c_int,
    pub color_key: u32,
}
impl Default for cui_flame_span {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_flame_view {
    pub start: f64,
    pub end: f64,
    pub scroll: f32,
}
impl Default for cui_flame_view {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_gantt_task {
    pub name: *const c_char,
    pub owner: *const c_char,
    pub start: c_int,
    pub end: c_int,
    pub progress: f32,
    pub tone: cui_tone,
    pub depends_on: c_int,
    pub milestone: bool,
    pub state: cui_gantt_state,
}
impl Default for cui_gantt_task {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_gauge_band {
    pub to: f32,
    pub tone: cui_tone,
    pub name: *const c_char,
}
impl Default for cui_gauge_band {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_gradient_result {
    pub changed: bool,
    pub added: c_int,
    pub removed: c_int,
    pub selected: c_int,
}
impl Default for cui_gradient_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_gradient_stop {
    pub pos: f32,
    pub color: cui_color,
}
impl Default for cui_gradient_stop {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_graph_edge {
    pub from: c_int,
    pub to: c_int,
    pub weight: f32,
    pub label: *const c_char,
    pub style: cui_graph_edge_style,
    pub tone: cui_tone,
}
impl Default for cui_graph_edge {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_graph_node {
    pub label: *const c_char,
    pub detail: *const c_char,
    pub tone: cui_tone,
}
impl Default for cui_graph_node {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_graph_result {
    pub clicked: c_int,
    pub activated: c_int,
    pub hovered: c_int,
}
impl Default for cui_graph_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_grid_column {
    pub title: *const c_char,
    pub width: f32,
    pub align: cui_text_align,
    pub sortable: bool,
    pub fixed: bool,
    pub priority: c_int,
    pub descending_first: bool,
}
impl Default for cui_grid_column {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_hex_range {
    pub offset: usize,
    pub length: usize,
    pub tone: cui_tone,
    pub label: *const c_char,
}
impl Default for cui_hex_range {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_hex_result {
    pub selection: cui_hex_selection,
    pub selection_changed: bool,
    pub edited: bool,
    pub edit_offset: usize,
    pub edit_length: usize,
    pub hovered: i64,
    pub copied: bool,
}
impl Default for cui_hex_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_hex_selection {
    pub start: usize,
    pub length: usize,
    pub cursor: usize,
}
impl Default for cui_hex_selection {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_histogram_series {
    pub name: *const c_char,
    pub counts: *const f32,
    pub tone: cui_tone,
}
impl Default for cui_histogram_series {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_image_view {
    pub zoom: f32,
    pub cx: f32,
    pub cy: f32,
}
impl Default for cui_image_view {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_input_event {
    pub kind: cui_input_event_kind,
    pub position: cui_vec2,
    pub delta: cui_vec2,
    pub button: cui_mouse_button,
    pub key: cui_key,
    pub mods: c_int,
    pub finger: c_int,
    pub down: bool,
    pub focused: bool,
    pub text: *const c_char,
    pub phase: cui_scroll_phase,
    pub scale: f32,
}
impl Default for cui_input_event {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_kanban_move {
    pub card: c_int,
    pub from_column: c_int,
    pub to_column: c_int,
    pub to_index: c_int,
}
impl Default for cui_kanban_move {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_key_combo {
    pub mods: c_int,
    pub key: cui_key,
}
impl Default for cui_key_combo {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_keymap_binding {
    pub combo: cui_key_combo,
    pub action: *const c_char,
    pub category: c_int,
}
impl Default for cui_keymap_binding {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_keymap_result {
    pub clicked: cui_key,
    pub conflicts: c_int,
}
impl Default for cui_keymap_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_kv_pair {
    pub key: [c_char; 64],
    pub value: [c_char; 256],
    pub enabled: bool,
    pub secret: bool,
}
impl Default for cui_kv_pair {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_live_user {
    pub name: *const c_char,
    pub color: cui_color,
    pub tone: cui_tone,
    pub x: f32,
    pub y: f32,
    pub says: *const c_char,
    pub speaking: bool,
    pub away: bool,
    pub avatar: cui_texture,
}
impl Default for cui_live_user {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_log_buffer {
    pub now: f64,
    pub lines: *mut cui_log_line,
    pub line_cap: c_int,
    pub text: *mut c_char,
    pub text_cap: u32,
    pub first: c_int,
    pub count: c_int,
    pub text_end: u32,
    pub total: u64,
    pub level_count: [c_int; 5],
}
impl Default for cui_log_buffer {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_log_line {
    pub offset: u32,
    pub len: u32,
    pub time: f64,
    pub level: u8,
}
impl Default for cui_log_line {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_markdown_result {
    pub link: *const c_char,
    pub hovered_link: *const c_char,
    pub task_offset: c_int,
    pub task_line: c_int,
    pub task_checked: bool,
    pub height: f32,
}
impl Default for cui_markdown_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_meter_part {
    pub name: *const c_char,
    pub value: f32,
    pub color: cui_color,
    pub density: f32,
}
impl Default for cui_meter_part {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_model {
    pub name: *const c_char,
    pub detail: *const c_char,
    pub badge: *const c_char,
    pub icon: *const c_char,
}
impl Default for cui_model {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_month_event {
    pub title: *const c_char,
    pub start: cui_date,
    pub end: cui_date,
    pub time: f32,
    pub all_day: bool,
    pub tone: cui_tone,
}
impl Default for cui_month_event {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_month_result {
    pub event: c_int,
    pub day_clicked: bool,
    pub day_activated: bool,
    pub month_changed: bool,
    pub moved: c_int,
    pub moved_days: c_int,
}
impl Default for cui_month_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_net_request {
    pub name: *const c_char,
    pub method: *const c_char,
    pub status: c_int,
    pub r#type: *const c_char,
    pub size: f64,
    pub start: f64,
    pub timing: [f32; 6],
}
impl Default for cui_net_request {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_node_view {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
}
impl Default for cui_node_view {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_now_playing {
    pub title: *const c_char,
    pub artist: *const c_char,
    pub art: cui_texture,
    pub art_color: cui_color,
    pub position: f32,
    pub duration: f32,
    pub playing: bool,
}
impl Default for cui_now_playing {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_path_bar_result {
    pub clicked: c_int,
    pub submitted: *const c_char,
    pub editing: bool,
}
impl Default for cui_path_bar_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_pipeline_job {
    pub name: *const c_char,
    pub stage: c_int,
    pub status: cui_job_status,
    pub duration: f32,
    pub allow_failure: bool,
}
impl Default for cui_pipeline_job {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_pipeline_result {
    pub clicked: c_int,
    pub hovered: c_int,
}
impl Default for cui_pipeline_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_plan_step {
    pub title: *const c_char,
    pub detail: *const c_char,
    pub status: cui_task_status,
}
impl Default for cui_plan_step {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_platform_iface {
    pub user: *mut c_void,
    pub set_clipboard: Option<unsafe extern "C" fn(*mut c_void, *const c_char)>,
    pub get_clipboard: Option<unsafe extern "C" fn(*mut c_void) -> *const c_char>,
    pub set_cursor: Option<unsafe extern "C" fn(*mut c_void, cui_cursor)>,
    pub set_text_input_rect: Option<unsafe extern "C" fn(*mut c_void, cui_rect)>,
    pub draw_emoji: Option<unsafe extern "C" fn(*mut c_void, *const c_char, c_int, c_int, *mut u8) -> bool>,
    pub window_frame: Option<unsafe extern "C" fn(*mut c_void, *mut cui_window_frame) -> bool>,
    pub window_button: Option<unsafe extern "C" fn(*mut c_void, cui_window_button)>,
    pub set_edit_doc: Option<unsafe extern "C" fn(*mut c_void, *const c_char, c_int, c_int, bool, *const c_void)>,
}
impl Default for cui_platform_iface {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_presence_user {
    pub name: *const c_char,
    pub color: cui_color,
    pub avatar: cui_texture,
    pub idle: bool,
}
impl Default for cui_presence_user {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_problems_result {
    pub selected: c_int,
    pub activated: c_int,
    pub shown: c_int,
}
impl Default for cui_problems_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_prompt_suggestion {
    pub icon: *const c_char,
    pub title: *const c_char,
    pub detail: *const c_char,
}
impl Default for cui_prompt_suggestion {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_query_field {
    pub name: *const c_char,
    pub r#type: cui_query_type,
    pub choices: *const *const c_char,
    pub choice_count: c_int,
}
impl Default for cui_query_field {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_query_node {
    pub depth: c_int,
    pub group: bool,
    pub any: bool,
    pub field: c_int,
    pub op: c_int,
    pub value: [c_char; 64],
}
impl Default for cui_query_node {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_reaction {
    pub icon: *const c_char,
    pub count: c_int,
    pub active: bool,
}
impl Default for cui_reaction {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Default for cui_rect {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_regex_match {
    pub start: c_int,
    pub end: c_int,
    pub groups: c_int,
    pub group_start: [c_int; 10],
    pub group_end: [c_int; 10],
    pub group_name: [[c_char; 24]; 10],
}
impl Default for cui_regex_match {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_regex_tester_result {
    pub valid: bool,
    pub matches: c_int,
    pub error: *const c_char,
}
impl Default for cui_regex_tester_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_renderer_iface {
    pub user: *mut c_void,
    pub texture_create: Option<unsafe extern "C" fn(*mut c_void, c_int, c_int, cui_texture_format, *const c_void) -> cui_texture>,
    pub texture_update: Option<unsafe extern "C" fn(*mut c_void, cui_texture, c_int, c_int, c_int, c_int, *const c_void, c_int)>,
    pub texture_destroy: Option<unsafe extern "C" fn(*mut c_void, cui_texture)>,
}
impl Default for cui_renderer_iface {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_request_bar_result {
    pub send: bool,
    pub cancel: bool,
    pub changed: bool,
}
impl Default for cui_request_bar_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_sankey_link {
    pub from: c_int,
    pub to: c_int,
    pub value: f32,
}
impl Default for cui_sankey_link {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_scatter_series {
    pub name: *const c_char,
    pub points: *const cui_vec2,
    pub sizes: *const f32,
    pub count: c_int,
    pub color: cui_color,
}
impl Default for cui_scatter_series {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_schedule_result {
    pub changed: bool,
    pub valid: bool,
    pub next: i64,
}
impl Default for cui_schedule_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_scroll_blit {
    pub id: cui_id,
    pub x0: c_int,
    pub y0: c_int,
    pub x1: c_int,
    pub y1: c_int,
    pub dy_px: c_int,
    pub scroll_y_px: c_int,
    pub cmd_first: c_int,
    pub cmd_last: c_int,
}
impl Default for cui_scroll_blit {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_selection_action {
    pub icon: *const c_char,
    pub label: *const c_char,
    pub tone: cui_tone,
}
impl Default for cui_selection_action {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_series {
    pub name: *const c_char,
    pub values: *const f32,
    pub count: c_int,
    pub color: cui_color,
}
impl Default for cui_series {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_shadow {
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub alpha: f32,
}
impl Default for cui_shadow {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_size {
    pub kind: cui_size_kind,
    pub value: f32,
}
impl Default for cui_size {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_source {
    pub title: *const c_char,
    pub url: *const c_char,
    pub snippet: *const c_char,
}
impl Default for cui_source {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_speed_action {
    pub icon: *const c_char,
    pub label: *const c_char,
}
impl Default for cui_speed_action {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_stack_frame {
    pub function: *const c_char,
    pub file: *const c_char,
    pub line: c_int,
    pub column: c_int,
    pub external: bool,
    pub source: *const *const c_char,
    pub source_count: c_int,
    pub source_first: c_int,
}
impl Default for cui_stack_frame {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_stack_trace_result {
    pub clicked: c_int,
}
impl Default for cui_stack_trace_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_strings {
    pub month: [*const c_char; 12],
    pub month_short: [*const c_char; 12],
    pub weekday: [*const c_char; 7],
    pub weekday_short: [*const c_char; 7],
    pub weekday_min: [*const c_char; 7],
    pub today: *const c_char,
    pub day_first: bool,
}
impl Default for cui_strings {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_swipe_action {
    pub icon: *const c_char,
    pub label: *const c_char,
    pub tone: cui_tone,
}
impl Default for cui_swipe_action {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tab_bar_item {
    pub icon: *const c_char,
    pub label: *const c_char,
    pub badge: c_int,
}
impl Default for cui_tab_bar_item {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_table_column {
    pub title: *const c_char,
    pub width: cui_size,
    pub align: cui_text_align,
    pub sortable: bool,
    pub descending_first: bool,
}
impl Default for cui_table_column {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_table_sort {
    pub column: c_int,
    pub descending: bool,
    pub clearable: bool,
}
impl Default for cui_table_sort {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_terminal_buffer {
    pub text: *mut c_char,
    pub text_cap: u32,
    pub lines: *mut cui_terminal_line,
    pub line_cap: c_int,
    pub first: c_int,
    pub count: c_int,
    pub end: u32,
    pub total: u64,
    pub mode: u8,
    pub seq_n: u8,
    pub seq: [c_char; 30],
    pub cr: bool,
}
impl Default for cui_terminal_buffer {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_terminal_line {
    pub offset: u32,
    pub len: u32,
    pub cols: u32,
}
impl Default for cui_terminal_line {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_terminal_result {
    pub command: *const c_char,
    pub interrupt: bool,
}
impl Default for cui_terminal_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_test_explorer_result {
    pub selected: c_int,
    pub activated: c_int,
    pub run: c_int,
    pub run_all: bool,
    pub passed: c_int,
    pub failed: c_int,
    pub skipped: c_int,
    pub total: c_int,
}
impl Default for cui_test_explorer_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_test_item {
    pub name: *const c_char,
    pub depth: c_int,
    pub status: cui_job_status,
    pub duration: f32,
    pub message: *const c_char,
}
impl Default for cui_test_item {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_text_format {
    pub color: cui_tone,
    pub bold: bool,
    pub underline: bool,
    pub link: bool,
    pub style: c_int,
    pub size: f32,
    pub align: cui_format_align,
    pub list: cui_format_list,
}
impl Default for cui_text_format {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_text_mark {
    pub start: c_int,
    pub end: c_int,
    pub color: c_int,
}
impl Default for cui_text_mark {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_text_metrics {
    pub width: f32,
    pub height: f32,
    pub ascent: f32,
    pub descent: f32,
    pub line_height: f32,
}
impl Default for cui_text_metrics {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_text_style {
    pub name: *const c_char,
    pub size: f32,
    pub preview_size: f32,
    pub font: cui_font,
}
impl Default for cui_text_style {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_theme {
    pub colors: [cui_color; 35],
    pub tone_sky: cui_color,
    pub tone_teal: cui_color,
    pub tone_green: cui_color,
    pub tone_amber: cui_color,
    pub tone_rose: cui_color,
    pub tone_orchid: cui_color,
    pub tone_violet: cui_color,
    pub radius_control: f32,
    pub radius_panel: f32,
    pub radius_surface: f32,
    pub control_sm: f32,
    pub control_md: f32,
    pub control_lg: f32,
    pub text_xs: f32,
    pub text_sm: f32,
    pub text_body: f32,
    pub text_lg: f32,
    pub heading: [f32; 4],
    pub shadow_resting: [cui_shadow; 2],
    pub shadow_raised: [cui_shadow; 2],
    pub shadow_floating: [cui_shadow; 2],
    pub motion: f32,
    pub font_scale: f32,
    pub spacing: f32,
}
impl Default for cui_theme {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_ticker_item {
    pub label: *const c_char,
    pub value: *const c_char,
    pub delta: f32,
    pub lower_is_better: bool,
}
impl Default for cui_ticker_item {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_time_histogram_result {
    pub selection_changed: bool,
    pub hovered: c_int,
}
impl Default for cui_time_histogram_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_timeline_clip {
    pub start: f32,
    pub end: f32,
    pub offset: f32,
    pub name: *const c_char,
    pub selected: bool,
}
impl Default for cui_timeline_clip {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_timeline_editor_result {
    pub changed: bool,
    pub time_changed: bool,
    pub scrubbing: bool,
    pub play_toggled: bool,
    pub selection_changed: bool,
    pub view_changed: bool,
    pub keys_moved: bool,
    pub added_track: c_int,
    pub added_key: c_int,
    pub removed_keys: c_int,
    pub removed_clips: c_int,
    pub clip_track: c_int,
    pub clip: c_int,
    pub toggled: c_int,
    pub current_track: c_int,
    pub current_key: c_int,
    pub hovered_track: c_int,
    pub hovered_key: c_int,
}
impl Default for cui_timeline_editor_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_timeline_track {
    pub name: *const c_char,
    pub icon: *const c_char,
    pub depth: c_int,
    pub collapsed: bool,
    pub muted: bool,
    pub locked: bool,
    pub color: u8,
    pub keys: *mut cui_curve_key,
    pub key_count: c_int,
    pub key_capacity: c_int,
    pub key_selected: *mut bool,
    pub clips: *mut cui_timeline_clip,
    pub clip_count: c_int,
}
impl Default for cui_timeline_track {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_timeline_view {
    pub start: f32,
    pub end: f32,
    pub scroll: f32,
}
impl Default for cui_timeline_view {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_toc_item {
    pub title: *const c_char,
    pub anchor: *const c_char,
    pub level: c_int,
}
impl Default for cui_toc_item {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tour_step {
    pub target: cui_id,
    pub title: *const c_char,
    pub body: *const c_char,
    pub placement: cui_placement,
}
impl Default for cui_tour_step {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_trace_link {
    pub from: c_int,
    pub to: c_int,
    pub tone: cui_tone,
    pub width: f32,
    pub dashed: bool,
}
impl Default for cui_trace_link {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_trace_marker {
    pub name: *const c_char,
    pub time: f64,
    pub tone: cui_tone,
}
impl Default for cui_trace_marker {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_trace_result {
    pub selection_changed: bool,
    pub view_changed: bool,
    pub hovered: c_int,
    pub hovered_link: c_int,
    pub hovered_track: c_int,
    pub has_hover_time: bool,
    pub hover_time: f64,
}
impl Default for cui_trace_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_trace_span {
    pub name: *const c_char,
    pub start: f64,
    pub end: f64,
    pub track: c_int,
    pub depth: c_int,
    pub color_key: u32,
}
impl Default for cui_trace_span {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_trace_track {
    pub name: *const c_char,
    pub collapsed: bool,
}
impl Default for cui_trace_track {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_trace_view {
    pub start: f64,
    pub end: f64,
    pub scroll: f32,
    pub mark_start: f64,
    pub mark_end: f64,
}
impl Default for cui_trace_view {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tree_node {
    pub parent: c_int,
    pub first_child: c_int,
    pub next_sibling: c_int,
    pub flags: u32,
}
impl Default for cui_tree_node {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_tree_table_events {
    pub activated: c_int,
    pub expanded: c_int,
    pub collapsed: c_int,
    pub load: *const c_int,
    pub load_count: c_int,
    pub selection_changed: bool,
    pub sort_changed: bool,
    pub dropped: *const c_int,
    pub drop_count: c_int,
    pub drop_target: c_int,
    pub drop_where: c_int,
}
impl Default for cui_tree_table_events {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_uptime_result {
    pub service: c_int,
    pub day: c_int,
}
impl Default for cui_uptime_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_uptime_service {
    pub name: *const c_char,
    pub days: *const f32,
    pub day_count: c_int,
}
impl Default for cui_uptime_service {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_vec2 {
    pub x: f32,
    pub y: f32,
}
impl Default for cui_vec2 {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_vertex {
    pub x: f32,
    pub y: f32,
    pub u: f32,
    pub v: f32,
    pub lx: f32,
    pub ly: f32,
    pub hw: f32,
    pub hh: f32,
    pub r_tl: f32,
    pub r_tr: f32,
    pub r_br: f32,
    pub r_bl: f32,
    pub border: f32,
    pub mode: f32,
    pub color: cui_color,
    pub border_color: cui_color,
}
impl Default for cui_vertex {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_viz_item {
    pub label: *const c_char,
    pub value: f32,
    pub color: cui_color,
}
impl Default for cui_viz_item {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_voice_note {
    pub levels: *const f32,
    pub count: c_int,
    pub position: f32,
    pub duration: f32,
    pub speed: f32,
    pub playing: bool,
}
impl Default for cui_voice_note {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_waterfall_result {
    pub clicked: c_int,
    pub activated: c_int,
    pub hovered: c_int,
}
impl Default for cui_waterfall_result {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_window_frame {
    pub maximized: bool,
    pub resizable: bool,
    pub system_buttons: bool,
    pub system_buttons_rect: cui_rect,
}
impl Default for cui_window_frame {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_window_placement {
    pub x: c_int,
    pub y: c_int,
    pub width: c_int,
    pub height: c_int,
    pub state: cui_window_state,
    pub has_position: bool,
}
impl Default for cui_window_placement {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct cui_x11_window {
    pub display: *mut c_void,
    pub window: c_ulong,
    pub width: c_int,
    pub height: c_int,
    pub wl_surface: *mut c_void,
}
impl Default for cui_x11_window {
    fn default() -> Self {
        // SAFETY: todos os campos aceitam o padrão de bits zero.
        unsafe { core::mem::zeroed() }
    }
}

unsafe extern "C" {
    pub fn cui_accent_name(accent: cui_accent) -> *const c_char;
    pub fn cui_accordion_begin(ui: *mut cui_ctx, title: *const c_char, open: *mut bool) -> bool;
    pub fn cui_accordion_end(ui: *mut cui_ctx);
    pub fn cui_activity_rings_ex(ui: *mut cui_ctx, id: *const c_char, rings: *const cui_viz_item, count: c_int, opts: *const cui_rings_opts) -> c_int;
    pub fn cui_agent_plan_ex(ui: *mut cui_ctx, id: *const c_char, steps: *const cui_plan_step, count: c_int, opts: *const cui_agent_plan_opts) -> c_int;
    pub fn cui_agent_status_ex(ui: *mut cui_ctx, text: *const c_char, opts: *const cui_agent_status_opts);
    pub fn cui_alert_ex(ui: *mut cui_ctx, title: *const c_char, opts: *const cui_alert_opts) -> bool;
    pub fn cui_alpha(c: cui_color, alpha_multiplier: f32) -> cui_color;
    pub fn cui_animate(ui: *mut cui_ctx, id: cui_id, target: f32) -> f32;
    pub fn cui_animate_spring(ui: *mut cui_ctx, id: cui_id, target: f32, duration: f32, bounce: f32) -> f32;
    pub fn cui_api_explorer_ex(ui: *mut cui_ctx, id: *const c_char, endpoints: *const cui_api_endpoint, count: c_int, opts: *const cui_api_explorer_opts) -> cui_api_explorer_result;
    pub fn cui_app_backdrop(app: *mut cui_app) -> cui_window_backdrop;
    pub fn cui_app_backdrop_opacity(app: *mut cui_app) -> u8;
    pub fn cui_app_backend(app: *mut cui_app) -> *const c_char;
    pub fn cui_app_close_requested(app: *mut cui_app) -> bool;
    pub fn cui_app_create(desc: *const cui_app_desc) -> *mut cui_app;
    pub fn cui_app_create_with_backdrop(desc: *const cui_app_desc, backdrop: cui_window_backdrop, backdrop_opacity: u8) -> *mut cui_app;
    pub fn cui_app_custom_title_bar(app: *mut cui_app) -> bool;
    pub fn cui_app_destroy(app: *mut cui_app);
    pub fn cui_app_file_dialog(app: *mut cui_app, opts: *const cui_file_dialog_opts, out: *mut c_char, cap: usize) -> bool;
    pub fn cui_app_follow_system_theme(app: *mut cui_app, follow: bool);
    pub fn cui_app_frame(app: *mut cui_app) -> bool;
    pub fn cui_app_fullscreen(app: *mut cui_app);
    pub fn cui_app_is_software(app: *mut cui_app) -> bool;
    pub fn cui_app_maximize(app: *mut cui_app);
    pub fn cui_app_minimize(app: *mut cui_app);
    pub fn cui_app_native_display(app: *mut cui_app) -> *mut c_void;
    pub fn cui_app_native_window(app: *mut cui_app) -> *mut c_void;
    pub fn cui_app_open_url(url: *const c_char) -> bool;
    pub fn cui_app_placement(app: *mut cui_app, out: *mut cui_window_placement) -> bool;
    pub fn cui_app_quit(app: *mut cui_app);
    pub fn cui_app_restore(app: *mut cui_app);
    pub fn cui_app_run(desc: *const cui_app_desc, frame: Option<unsafe extern "C" fn(*mut cui_ctx, *mut c_void)>, user: *mut c_void) -> c_int;
    pub fn cui_app_run_with_backdrop(desc: *const cui_app_desc, backdrop: cui_window_backdrop, backdrop_opacity: u8, frame: Option<unsafe extern "C" fn(*mut cui_ctx, *mut c_void)>, user: *mut c_void) -> c_int;
    pub fn cui_app_screenshot(app: *mut cui_app, rgba: *mut c_void, width: c_int, height: c_int) -> bool;
    pub fn cui_app_set_backdrop(app: *mut cui_app, backdrop: cui_window_backdrop) -> bool;
    pub fn cui_app_set_backdrop_opacity(app: *mut cui_app, opacity: u8);
    pub fn cui_app_set_custom_title_bar(app: *mut cui_app, custom: bool) -> bool;
    pub fn cui_app_set_intercept_close(app: *mut cui_app, intercept: bool);
    pub fn cui_app_set_live_frame(app: *mut cui_app, frame: Option<unsafe extern "C" fn(*mut cui_ctx, *mut c_void)>, user: *mut c_void);
    pub fn cui_app_set_position(app: *mut cui_app, x: c_int, y: c_int);
    pub fn cui_app_set_size(app: *mut cui_app, width: c_int, height: c_int);
    pub fn cui_app_set_sw_threads(app: *mut cui_app, threads: c_int);
    pub fn cui_app_set_title(app: *mut cui_app, title: *const c_char);
    pub fn cui_app_size(app: *mut cui_app) -> cui_vec2;
    pub fn cui_app_ui(app: *mut cui_app) -> *mut cui_ctx;
    pub fn cui_app_wake(app: *mut cui_app);
    pub fn cui_app_window_state(app: *mut cui_app) -> cui_window_state;
    pub fn cui_aspect_picker_ex(ui: *mut cui_ctx, label: *const c_char, index: *mut c_int, opts: *const cui_aspect_picker_opts) -> bool;
    pub fn cui_avatar_ex(ui: *mut cui_ctx, name: *const c_char, opts: *const cui_avatar_opts);
    pub fn cui_avatar_group(ui: *mut cui_ctx, names: *const *const c_char, count: c_int, max_visible: c_int, size: f32);
    pub fn cui_avatar_upload(ui: *mut cui_ctx, id: *const c_char, name: *const c_char, image: *mut cui_texture, size: f32) -> c_int;
    pub fn cui_badge_ex(ui: *mut cui_ctx, text: *const c_char, opts: *const cui_badge_opts);
    pub fn cui_banner_ex(ui: *mut cui_ctx, text: *const c_char, open: *mut bool, opts: *const cui_banner_opts) -> bool;
    pub fn cui_bar_chart_ex(ui: *mut cui_ctx, id: *const c_char, series: *const cui_series, count: c_int, opts: *const cui_chart_opts);
    pub fn cui_bar_list_ex(ui: *mut cui_ctx, id: *const c_char, items: *const cui_viz_item, count: c_int, opts: *const cui_bar_list_opts) -> c_int;
    pub fn cui_begin_frame(ui: *mut cui_ctx, dt: f32);
    pub fn cui_blame_ex(ui: *mut cui_ctx, id: *const c_char, lines: *const *const c_char, line_commit: *const c_int, line_count: c_int, commits: *const cui_blame_commit, commit_count: c_int, opts: *const cui_blame_opts) -> cui_blame_result;
    pub fn cui_board_activated(ui: *mut cui_ctx, item_id: *mut c_int, x: *mut f32, y: *mut f32) -> bool;
    pub fn cui_board_begin_ex(ui: *mut cui_ctx, id: *const c_char, view: *mut cui_node_view, opts: *const cui_board_opts) -> bool;
    pub fn cui_board_end(ui: *mut cui_ctx);
    pub fn cui_board_item_begin_ex(ui: *mut cui_ctx, item_id: c_int, rect: *mut cui_rect, opts: *const cui_board_item_opts) -> bool;
    pub fn cui_board_item_deleted(ui: *mut cui_ctx, item_id: *mut c_int) -> bool;
    pub fn cui_board_item_end(ui: *mut cui_ctx);
    pub fn cui_board_label_changed(ui: *mut cui_ctx, link_id: *mut c_int) -> bool;
    pub fn cui_board_link_created(ui: *mut cui_ctx, from_item: *mut c_int, to_item: *mut c_int) -> bool;
    pub fn cui_board_link_dropped(ui: *mut cui_ctx, from_item: *mut c_int, x: *mut f32, y: *mut f32) -> bool;
    pub fn cui_board_link_ex(ui: *mut cui_ctx, link_id: c_int, from_item: c_int, to_item: c_int, opts: *const cui_board_link_opts) -> bool;
    pub fn cui_board_link_removed(ui: *mut cui_ctx, link_id: *mut c_int) -> bool;
    pub fn cui_board_menu_begin(ui: *mut cui_ctx, id: *const c_char, target: *mut cui_board_target) -> bool;
    pub fn cui_board_menu_end(ui: *mut cui_ctx);
    pub fn cui_board_selected(ui: *mut cui_ctx, item_id: c_int) -> bool;
    pub fn cui_box_begin(ui: *mut cui_ctx, opts: *const cui_box) -> cui_id;
    pub fn cui_box_end(ui: *mut cui_ctx);
    pub fn cui_breadcrumb(ui: *mut cui_ctx, items: *const *const c_char, count: c_int) -> c_int;
    pub fn cui_button_ex(ui: *mut cui_ctx, label: *const c_char, opts: *const cui_button_opts) -> bool;
    pub fn cui_button_group_begin(ui: *mut cui_ctx);
    pub fn cui_button_group_end(ui: *mut cui_ctx);
    pub fn cui_calendar(ui: *mut cui_ctx, id: *const c_char, value: *mut cui_date) -> bool;
    pub fn cui_calendar_heatmap_ex(ui: *mut cui_ctx, id: *const c_char, start: cui_date, values: *const f32, days: c_int, opts: *const cui_calendar_heatmap_opts) -> c_int;
    pub fn cui_candlestick_ex(ui: *mut cui_ctx, id: *const c_char, candles: *const cui_candle, count: c_int, opts: *const cui_candlestick_opts) -> c_int;
    pub fn cui_canvas(ui: *mut cui_ctx, id: *const c_char, width: cui_size, height: cui_size, paint: cui_paint_fn, user: *const c_void, user_size: usize) -> cui_canvas_result;
    pub fn cui_canvas_controls_ex(ui: *mut cui_ctx, id: *const c_char, view: *mut cui_node_view, opts: *const cui_canvas_controls_opts) -> c_int;
    pub fn cui_canvas_ex(ui: *mut cui_ctx, id: *const c_char, width: cui_size, height: cui_size, paint: cui_paint_fn, user: *const c_void, user_size: usize, opts: *const cui_canvas_opts) -> cui_canvas_result;
    pub fn cui_card_begin(ui: *mut cui_ctx, opts: *const cui_card_opts) -> bool;
    pub fn cui_card_end(ui: *mut cui_ctx);
    pub fn cui_card_stack_begin(ui: *mut cui_ctx, id: *const c_char, count: c_int, opts: *const cui_card_stack_opts);
    pub fn cui_card_stack_end(ui: *mut cui_ctx) -> c_int;
    pub fn cui_card_stack_item_begin(ui: *mut cui_ctx, depth: c_int);
    pub fn cui_card_stack_item_end(ui: *mut cui_ctx);
    pub fn cui_carousel_begin(ui: *mut cui_ctx, id: *const c_char, count: c_int, index: *mut c_int, opts: *const cui_carousel_opts) -> bool;
    pub fn cui_carousel_end(ui: *mut cui_ctx);
    pub fn cui_carousel_slide_begin(ui: *mut cui_ctx);
    pub fn cui_carousel_slide_end(ui: *mut cui_ctx);
    pub fn cui_chat_composer_ex(ui: *mut cui_ctx, id: *const c_char, buf: *mut c_char, cap: usize, opts: *const cui_composer_opts) -> c_int;
    pub fn cui_chat_divider(ui: *mut cui_ctx, label: *const c_char);
    pub fn cui_chat_message_ex(ui: *mut cui_ctx, text: *const c_char, opts: *const cui_chat_opts);
    pub fn cui_checkbox_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut bool, opts: *const cui_check_opts) -> bool;
    pub fn cui_checklist_ex(ui: *mut cui_ctx, id: *const c_char, steps: *mut cui_check_step, count: c_int, opts: *const cui_checklist_opts) -> c_int;
    pub fn cui_chip_ex(ui: *mut cui_ctx, label: *const c_char, selected: *mut bool, opts: *const cui_chip_opts) -> bool;
    pub fn cui_citation(ui: *mut cui_ctx, number: c_int, source: *const cui_source) -> bool;
    pub fn cui_code(ui: *mut cui_ctx, text: *const c_char);
    pub fn cui_code_block_ex(ui: *mut cui_ctx, id: *const c_char, code: *const c_char, opts: *const cui_code_opts);
    pub fn cui_code_editor_ex(ui: *mut cui_ctx, id: *const c_char, buf: *mut c_char, cap: usize, opts: *const cui_code_editor_opts) -> cui_code_editor_result;
    pub fn cui_code_editor_find(ui: *mut cui_ctx, id: *const c_char, query: *const c_char);
    pub fn cui_code_editor_goto(ui: *mut cui_ctx, id: *const c_char, line: c_int, column: c_int);
    pub fn cui_code_editor_select(ui: *mut cui_ctx, id: *const c_char, anchor: c_int, cursor: c_int);
    pub fn cui_color_of(ui: *mut cui_ctx, c: cui_color) -> cui_color;
    pub fn cui_color_picker(ui: *mut cui_ctx, id: *const c_char, value: *mut cui_color) -> bool;
    pub fn cui_column_begin(ui: *mut cui_ctx, opts: *const cui_box) -> cui_id;
    pub fn cui_command_palette(ui: *mut cui_ctx, open: *mut bool, commands: *const cui_command, count: c_int) -> c_int;
    pub fn cui_command_palette_query(ui: *mut cui_ctx) -> *const c_char;
    pub fn cui_comment_ex(ui: *mut cui_ctx, id: *const c_char, author: *const c_char, text: *const c_char, opts: *const cui_comment_opts) -> c_int;
    pub fn cui_commit_graph_ex(ui: *mut cui_ctx, id: *const c_char, commits: *const cui_commit, count: c_int, opts: *const cui_commit_graph_opts) -> cui_commit_graph_result;
    pub fn cui_component_has_input(ui: *mut cui_ctx, id: cui_id) -> bool;
    pub fn cui_confirm_button_ex(ui: *mut cui_ctx, label: *const c_char, opts: *const cui_confirm_opts) -> bool;
    pub fn cui_confirm_popover_ex(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_confirm_popover_opts) -> bool;
    pub fn cui_context_menu_begin(ui: *mut cui_ctx, id: *const c_char) -> bool;
    pub fn cui_context_menu_end(ui: *mut cui_ctx);
    pub fn cui_context_meter_ex(ui: *mut cui_ctx, id: *const c_char, used: f32, limit: f32, opts: *const cui_context_opts);
    pub fn cui_control_tile_ex(ui: *mut cui_ctx, label: *const c_char, on: *mut bool, opts: *const cui_tile_opts) -> bool;
    pub fn cui_copy_button(ui: *mut cui_ctx, id: *const c_char, text: *const c_char) -> bool;
    pub fn cui_countdown_ex(ui: *mut cui_ctx, id: *const c_char, seconds_left: f64, opts: *const cui_countdown_opts);
    pub fn cui_counter_ex(ui: *mut cui_ctx, id: *const c_char, value: f64, opts: *const cui_counter_opts);
    pub fn cui_coverage_ex(ui: *mut cui_ctx, id: *const c_char, files: *const cui_coverage_file, count: c_int, opts: *const cui_coverage_opts) -> cui_coverage_result;
    pub fn cui_create(desc: *const cui_ctx_desc) -> *mut cui_ctx;
    pub fn cui_cron_describe(ui: *mut cui_ctx, cron: *const c_char) -> *const c_char;
    pub fn cui_cron_next(cron: *const c_char, after: i64, utc_offset: c_int, next: *mut i64) -> bool;
    pub fn cui_cropper_ex(ui: *mut cui_ctx, id: *const c_char, tex: cui_texture, image_w: c_int, image_h: c_int, crop: *mut cui_rect, opts: *const cui_cropper_opts) -> bool;
    pub fn cui_curve_editor_ex(ui: *mut cui_ctx, id: *const c_char, keys: *mut cui_curve_key, count: *mut c_int, capacity: c_int, opts: *const cui_curve_opts) -> cui_curve_result;
    pub fn cui_curve_eval(keys: *const cui_curve_key, count: c_int, x: f32) -> f32;
    pub fn cui_data_grid_begin_ex(ui: *mut cui_ctx, id: *const c_char, columns: *const cui_grid_column, column_count: c_int, row_count: c_int, first: *mut c_int, last: *mut c_int, opts: *const cui_grid_opts) -> bool;
    pub fn cui_data_grid_cell(ui: *mut cui_ctx);
    pub fn cui_data_grid_cell_edit(ui: *mut cui_ctx, buf: *mut c_char, cap: usize) -> bool;
    pub fn cui_data_grid_cell_text(ui: *mut cui_ctx, text: *const c_char);
    pub fn cui_data_grid_edit(ui: *mut cui_ctx, buf: *mut c_char, cap: usize) -> bool;
    pub fn cui_data_grid_end(ui: *mut cui_ctx);
    pub fn cui_data_grid_row(ui: *mut cui_ctx, row: c_int) -> bool;
    pub fn cui_date_from_days(days: c_int) -> cui_date;
    pub fn cui_date_picker_ex(ui: *mut cui_ctx, id: *const c_char, value: *mut cui_date, opts: *const cui_date_opts) -> bool;
    pub fn cui_date_range_picker_ex(ui: *mut cui_ctx, id: *const c_char, range: *mut cui_date_range, opts: *const cui_date_range_opts) -> bool;
    pub fn cui_date_to_days(d: cui_date) -> c_int;
    pub fn cui_date_today() -> cui_date;
    pub fn cui_delta_time(ui: *mut cui_ctx) -> f32;
    pub fn cui_destroy(ui: *mut cui_ctx);
    pub fn cui_dialog_begin(ui: *mut cui_ctx, title: *const c_char, open: *mut bool, opts: *const cui_dialog_opts) -> bool;
    pub fn cui_dialog_end(ui: *mut cui_ctx);
    pub fn cui_dialog_footer_begin(ui: *mut cui_ctx);
    pub fn cui_dialog_footer_end(ui: *mut cui_ctx);
    pub fn cui_diff_compute(old_text: *const c_char, old_len: usize, new_text: *const c_char, new_len: usize, s: c_uint, hunks: *mut cui_diff_hunk, cap: c_int, stats: *mut cui_diff_stats) -> c_int;
    pub fn cui_diff_view_ex(ui: *mut cui_ctx, id: *const c_char, old_text: *const c_char, new_text: *const c_char, opts: *const cui_diff_opts) -> cui_diff_result;
    pub fn cui_diff_view_rows(ui: *mut cui_ctx, id: *const c_char, rows: *mut cui_diff_row, first: c_int, cap: c_int) -> c_int;
    pub fn cui_diff_words(old_line: *const c_char, old_len: c_int, new_line: *const c_char, new_len: c_int, old_ranges: *mut cui_diff_range, old_count: *mut c_int, new_ranges: *mut cui_diff_range, new_count: *mut c_int, cap: c_int) -> bool;
    pub fn cui_dispatch_input(ui: *mut cui_ctx, event: *const cui_input_event, route: cui_input_route_fn, user: *mut c_void);
    pub fn cui_doc_tabs_ex(ui: *mut cui_ctx, id: *const c_char, tabs: *const cui_doc_tab, count: c_int, selected: *mut c_int, opts: *const cui_doc_tabs_opts) -> cui_doc_tabs_result;
    pub fn cui_dock_begin(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_dock_opts);
    pub fn cui_dock_end(ui: *mut cui_ctx);
    pub fn cui_dock_item_ex(ui: *mut cui_ctx, icon: *const c_char, label: *const c_char, opts: *const cui_dock_item_opts) -> bool;
    pub fn cui_dock_load(ui: *mut cui_ctx, id: *const c_char, text: *const c_char) -> bool;
    pub fn cui_dock_panel_begin_ex(ui: *mut cui_ctx, title: *const c_char, open: *mut bool, opts: *const cui_dock_panel_opts) -> bool;
    pub fn cui_dock_panel_end(ui: *mut cui_ctx);
    pub fn cui_dock_save(ui: *mut cui_ctx, id: *const c_char, buf: *mut c_char, cap: usize) -> usize;
    pub fn cui_dock_separator(ui: *mut cui_ctx);
    pub fn cui_dockspace_begin_ex(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_dockspace_opts);
    pub fn cui_dockspace_end(ui: *mut cui_ctx);
    pub fn cui_donut_chart_ex(ui: *mut cui_ctx, id: *const c_char, values: *const f32, labels: *const *const c_char, count: c_int, opts: *const cui_chart_opts);
    pub fn cui_dot_chart_ex(ui: *mut cui_ctx, id: *const c_char, series: *const cui_dot_series, series_count: c_int, count: c_int, opts: *const cui_dot_chart_opts) -> cui_dot_chart_result;
    pub fn cui_dot_display_ex(ui: *mut cui_ctx, text: *const c_char, opts: *const cui_dot_display_opts);
    pub fn cui_dpi_scale(ui: *mut cui_ctx) -> f32;
    pub fn cui_draw_arc(ui: *mut cui_ctx, center: cui_vec2, radius: f32, a0: f32, a1: f32, thickness: f32, color: cui_color);
    pub fn cui_draw_circle(ui: *mut cui_ctx, center: cui_vec2, radius: f32, color: cui_color);
    pub fn cui_draw_emoji(ui: *mut cui_ctx, utf8: *const c_char, len: c_int, r: cui_rect);
    pub fn cui_draw_icon(ui: *mut cui_ctx, icon: *const c_char, r: cui_rect, size: f32, color: cui_color);
    pub fn cui_draw_image(ui: *mut cui_ctx, tex: cui_texture, r: cui_rect, uv: cui_rect, radius: cui_corners, tint: cui_color);
    pub fn cui_draw_line(ui: *mut cui_ctx, a: cui_vec2, b: cui_vec2, thickness: f32, color: cui_color);
    pub fn cui_draw_polygon(ui: *mut cui_ctx, points: *const cui_vec2, count: c_int, color: cui_color);
    pub fn cui_draw_polyline(ui: *mut cui_ctx, points: *const cui_vec2, count: c_int, thickness: f32, color: cui_color, closed: bool);
    pub fn cui_draw_rect(ui: *mut cui_ctx, r: cui_rect, radius: cui_corners, fill: cui_color);
    pub fn cui_draw_rect_border(ui: *mut cui_ctx, r: cui_rect, radius: cui_corners, fill: cui_color, border: cui_color, border_width: f32);
    pub fn cui_draw_rect_gradient(ui: *mut cui_ctx, r: cui_rect, radius: cui_corners, top: cui_color, bottom: cui_color);
    pub fn cui_draw_shadow(ui: *mut cui_ctx, r: cui_rect, radius: cui_corners, blur: f32, spread: f32, offset: cui_vec2, color: cui_color);
    pub fn cui_draw_text(ui: *mut cui_ctx, font: cui_font, size: f32, pos: cui_vec2, color: cui_color, text: *const c_char, len: c_int);
    pub fn cui_dropped_file(ui: *mut cui_ctx, index: c_int) -> *const c_char;
    pub fn cui_dropped_file_count(ui: *mut cui_ctx) -> c_int;
    pub fn cui_dropzone_ex(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_dropzone_opts) -> c_int;
    pub fn cui_emoji(ui: *mut cui_ctx, utf8: *const c_char, size: f32);
    pub fn cui_emoji_font_load_file(ui: *mut cui_ctx, path: *const c_char) -> bool;
    pub fn cui_emoji_font_load_memory(ui: *mut cui_ctx, data: *const c_void, size: usize, copy: bool) -> bool;
    pub fn cui_emoji_font_load_system(ui: *mut cui_ctx) -> bool;
    pub fn cui_emoji_picker_ex(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_emoji_picker_opts) -> *const c_char;
    pub fn cui_emoji_supported(ui: *mut cui_ctx, utf8: *const c_char, len: c_int) -> bool;
    pub fn cui_empty_state_ex(ui: *mut cui_ctx, title: *const c_char, opts: *const cui_empty_opts) -> bool;
    pub fn cui_end_frame(ui: *mut cui_ctx);
    pub fn cui_event_track_ex(ui: *mut cui_ctx, id: *const c_char, times: *mut f64, count: *mut c_int, capacity: c_int, min: f64, max: f64, opts: *const cui_event_track_opts) -> cui_event_track_result;
    pub fn cui_expandable_card_begin(ui: *mut cui_ctx, title: *const c_char, open: *mut bool, opts: *const cui_expandable_card_opts) -> bool;
    pub fn cui_expandable_card_end(ui: *mut cui_ctx);
    pub fn cui_expandable_text_ex(ui: *mut cui_ctx, id: *const c_char, text: *const c_char, opts: *const cui_expandable_text_opts) -> bool;
    pub fn cui_fader_ex(ui: *mut cui_ctx, id: *const c_char, value: *mut f32, min: f32, max: f32, opts: *const cui_fader_opts) -> bool;
    pub fn cui_feature_flags_ex(ui: *mut cui_ctx, id: *const c_char, flags: *mut cui_feature_flag, count: c_int, envs: *const *const c_char, env_count: c_int, opts: *const cui_feature_flags_opts) -> cui_feature_flags_result;
    pub fn cui_file_browser_ex(ui: *mut cui_ctx, id: *const c_char, path: *mut c_char, path_cap: usize, opts: *const cui_file_browser_opts) -> cui_file_browser_result;
    pub fn cui_file_drag_active(ui: *mut cui_ctx) -> bool;
    pub fn cui_file_picker_ex(ui: *mut cui_ctx, id: *const c_char, open: *mut bool, out: *mut c_char, out_cap: usize, opts: *const cui_file_picker_opts) -> bool;
    pub fn cui_filter_bar(ui: *mut cui_ctx, id: *const c_char, fields: *const cui_filter_field, count: c_int, selected: *mut u32, search: *mut c_char, search_cap: usize) -> bool;
    pub fn cui_flame_graph_ex(ui: *mut cui_ctx, id: *const c_char, spans: *const cui_flame_span, count: c_int, view: *mut cui_flame_view, selected: *mut c_int, opts: *const cui_flame_opts) -> cui_flame_result;
    pub fn cui_flame_sort(spans: *mut cui_flame_span, count: c_int);
    pub fn cui_flame_span_rect(ui: *mut cui_ctx, flame: cui_id, span: *const cui_flame_span) -> cui_rect;
    pub fn cui_flyout_mark(ui: *mut cui_ctx);
    pub fn cui_focus_id(ui: *mut cui_ctx, id: cui_id);
    pub fn cui_focus_visible(ui: *mut cui_ctx, id: cui_id) -> bool;
    pub fn cui_focused_id(ui: *mut cui_ctx) -> cui_id;
    pub fn cui_font_add_fallback(ui: *mut cui_ctx, font: cui_font, fallback: cui_font);
    pub fn cui_font_add_system_fallback(ui: *mut cui_ctx) -> cui_font;
    pub fn cui_font_load_file(ui: *mut cui_ctx, path: *const c_char) -> cui_font;
    pub fn cui_font_load_memory(ui: *mut cui_ctx, data: *const c_void, size: usize, copy: bool) -> cui_font;
    pub fn cui_font_set_role(ui: *mut cui_ctx, role: cui_font, font: cui_font);
    pub fn cui_format_bar_ex(ui: *mut cui_ctx, id: *const c_char, format: *mut cui_text_format, opts: *const cui_format_bar_opts) -> c_int;
    pub fn cui_frame_alloc(ui: *mut cui_ctx, size: usize) -> *mut c_void;
    pub fn cui_frame_count(ui: *mut cui_ctx) -> u64;
    pub fn cui_frame_strdup(ui: *mut cui_ctx, s: *const c_char) -> *mut c_char;
    pub fn cui_fs_list(user: *mut c_void, path: *const c_char, out: *mut cui_file_entry, cap: c_int, names: *mut c_char, names_cap: usize, hidden: bool) -> c_int;
    pub fn cui_funnel_ex(ui: *mut cui_ctx, id: *const c_char, stages: *const cui_viz_item, count: c_int, opts: *const cui_funnel_opts) -> c_int;
    pub fn cui_gantt_ex(ui: *mut cui_ctx, id: *const c_char, tasks: *mut cui_gantt_task, count: c_int, origin: cui_date, days: c_int, opts: *const cui_gantt_opts) -> c_int;
    pub fn cui_gap(ui: *mut cui_ctx, size: f32);
    pub fn cui_gauge(ui: *mut cui_ctx, label: *const c_char, value: f32, size: f32);
    pub fn cui_get_accent(ui: *mut cui_ctx) -> cui_accent;
    pub fn cui_get_clipboard_text(ui: *mut cui_ctx) -> *const c_char;
    pub fn cui_get_cursor(ui: *mut cui_ctx) -> cui_cursor;
    pub fn cui_get_draw_data(ui: *mut cui_ctx) -> *const cui_draw_data;
    pub fn cui_get_rect(ui: *mut cui_ctx, id: cui_id) -> cui_rect;
    pub fn cui_get_strings(ui: *mut cui_ctx) -> *const cui_strings;
    pub fn cui_get_theme_mode(ui: *mut cui_ctx) -> cui_theme_mode;
    pub fn cui_gl_create(loader: cui_gl_loader) -> *mut cui_gl_renderer;
    pub fn cui_gl_destroy(r: *mut cui_gl_renderer);
    pub fn cui_gl_iface(r: *mut cui_gl_renderer) -> cui_renderer_iface;
    pub fn cui_gl_is_software(r: *const cui_gl_renderer) -> bool;
    pub fn cui_gl_read_pixels(r: *mut cui_gl_renderer, width: c_int, height: c_int, rgba: *mut c_void);
    pub fn cui_gl_render(r: *mut cui_gl_renderer, dd: *const cui_draw_data, clear: bool);
    pub fn cui_gpu_create(window: *mut c_void, vsync: bool) -> *mut cui_gpu_renderer;
    pub fn cui_gpu_destroy(r: *mut cui_gpu_renderer);
    pub fn cui_gpu_iface(r: *mut cui_gpu_renderer) -> cui_renderer_iface;
    pub fn cui_gpu_render(r: *mut cui_gpu_renderer, dd: *const cui_draw_data);
    pub fn cui_gpu_render_capture(r: *mut cui_gpu_renderer, dd: *const cui_draw_data, rgba: *mut c_void) -> bool;
    pub fn cui_gradient_editor_ex(ui: *mut cui_ctx, id: *const c_char, stops: *mut cui_gradient_stop, count: *mut c_int, capacity: c_int, opts: *const cui_gradient_opts) -> cui_gradient_result;
    pub fn cui_gradient_eval(stops: *const cui_gradient_stop, count: c_int, t: f32) -> cui_color;
    pub fn cui_gradient_slider_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut f32, min: f32, max: f32, opts: *const cui_gradient_slider_opts) -> c_int;
    pub fn cui_gradient_text_ex(ui: *mut cui_ctx, text: *const c_char, opts: *const cui_gradient_text_opts);
    pub fn cui_graph_view_ex(ui: *mut cui_ctx, id: *const c_char, nodes: *const cui_graph_node, node_count: c_int, edges: *const cui_graph_edge, edge_count: c_int, opts: *const cui_graph_opts) -> cui_graph_result;
    pub fn cui_heading(ui: *mut cui_ctx, text: *const c_char, level: c_int);
    pub fn cui_heatmap_ex(ui: *mut cui_ctx, id: *const c_char, values: *const f32, rows: c_int, cols: c_int, opts: *const cui_heatmap_opts) -> c_int;
    pub fn cui_hex_view_ex(ui: *mut cui_ctx, id: *const c_char, data: *const u8, size: usize, sel: *mut cui_hex_selection, opts: *const cui_hex_view_opts) -> cui_hex_result;
    pub fn cui_hex_view_goto(ui: *mut cui_ctx, id: *const c_char, offset: usize);
    pub fn cui_histogram_slider_ex(ui: *mut cui_ctx, label: *const c_char, bins: *const f32, bin_count: c_int, lo: *mut f32, hi: *mut f32, min: f32, max: f32, opts: *const cui_histogram_opts) -> bool;
    pub fn cui_hold_button_ex(ui: *mut cui_ctx, label: *const c_char, opts: *const cui_hold_opts) -> bool;
    pub fn cui_hover_card_begin(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_hover_card_opts) -> bool;
    pub fn cui_hover_card_end(ui: *mut cui_ctx);
    pub fn cui_http_method_name(method: c_int) -> *const c_char;
    pub fn cui_http_reason(status: c_int) -> *const c_char;
    pub fn cui_icon(ui: *mut cui_ctx, icon: *const c_char, size: f32, color: cui_color);
    pub fn cui_icon_button_ex(ui: *mut cui_ctx, icon: *const c_char, opts: *const cui_button_opts) -> bool;
    pub fn cui_image_compare_ex(ui: *mut cui_ctx, id: *const c_char, before: cui_texture, after: cui_texture, pos: *mut f32, opts: *const cui_compare_opts) -> bool;
    pub fn cui_image_create(ui: *mut cui_ctx, w: c_int, h: c_int, rgba: *const c_void) -> cui_texture;
    pub fn cui_image_destroy(ui: *mut cui_ctx, tex: cui_texture);
    pub fn cui_image_ex(ui: *mut cui_ctx, tex: cui_texture, opts: *const cui_image_opts);
    pub fn cui_image_load(ui: *mut cui_ctx, path: *const c_char, w: *mut c_int, h: *mut c_int) -> cui_texture;
    pub fn cui_image_load_memory(ui: *mut cui_ctx, data: *const c_void, size: usize, w: *mut c_int, h: *mut c_int) -> cui_texture;
    pub fn cui_image_update(ui: *mut cui_ctx, tex: cui_texture, x: c_int, y: c_int, w: c_int, h: c_int, rgba: *const c_void, stride: c_int);
    pub fn cui_image_viewer_ex(ui: *mut cui_ctx, id: *const c_char, tex: cui_texture, image_w: c_int, image_h: c_int, view: *mut cui_image_view, opts: *const cui_image_viewer_opts) -> bool;
    pub fn cui_inline_edit_ex(ui: *mut cui_ctx, id: *const c_char, buf: *mut c_char, cap: usize, opts: *const cui_inline_edit_opts) -> c_int;
    pub fn cui_input_ex(ui: *mut cui_ctx, id: *const c_char, buf: *mut c_char, cap: usize, opts: *const cui_input_opts) -> c_int;
    pub fn cui_input_file_drop(ui: *mut cui_ctx, paths: *const *const c_char, count: c_int, x: f32, y: f32);
    pub fn cui_input_file_hover(ui: *mut cui_ctx, hovering: bool, x: f32, y: f32);
    pub fn cui_input_focus(ui: *mut cui_ctx, window_focused: bool);
    pub fn cui_input_key(ui: *mut cui_ctx, key: cui_key, down: bool, mods: c_int);
    pub fn cui_input_mouse_button(ui: *mut cui_ctx, button: cui_mouse_button, down: bool);
    pub fn cui_input_mouse_leave(ui: *mut cui_ctx);
    pub fn cui_input_mouse_move(ui: *mut cui_ctx, x: f32, y: f32);
    pub fn cui_input_pinch(ui: *mut cui_ctx, scale: f32);
    pub fn cui_input_repeated(ui: *mut cui_ctx) -> bool;
    pub fn cui_input_replace(ui: *mut cui_ctx, start_cp: c_int, del_cp: c_int, utf8: *const c_char);
    pub fn cui_input_replace_sel(ui: *mut cui_ctx, start_cp: c_int, del_cp: c_int, utf8: *const c_char, base_cp: c_int, extent_cp: c_int);
    pub fn cui_input_scroll(ui: *mut cui_ctx, dx: f32, dy: f32);
    pub fn cui_input_scroll_phase(ui: *mut cui_ctx, phase: cui_scroll_phase);
    pub fn cui_input_selection(ui: *mut cui_ctx, start_cp: c_int, end_cp: c_int);
    pub fn cui_input_text(ui: *mut cui_ctx, utf8: *const c_char);
    pub fn cui_input_touch(ui: *mut cui_ctx, finger: c_int, down: bool, x: f32, y: f32);
    pub fn cui_input_touch_cancel(ui: *mut cui_ctx, finger: c_int);
    pub fn cui_input_touch_move(ui: *mut cui_ctx, finger: c_int, x: f32, y: f32);
    pub fn cui_inspector_begin_ex(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_inspector_opts) -> bool;
    pub fn cui_inspector_end(ui: *mut cui_ctx);
    pub fn cui_inspector_group(ui: *mut cui_ctx, title: *const c_char, open: *mut bool) -> bool;
    pub fn cui_is_click_on_press(ui: *mut cui_ctx) -> bool;
    pub fn cui_is_disabled(ui: *mut cui_ctx) -> bool;
    pub fn cui_json_view_ex(ui: *mut cui_ctx, id: *const c_char, json: *const c_char, opts: *const cui_json_opts) -> bool;
    pub fn cui_json_view_selected_path(ui: *mut cui_ctx, id: *const c_char) -> *const c_char;
    pub fn cui_json_view_selected_value(ui: *mut cui_ctx, id: *const c_char) -> *const c_char;
    pub fn cui_kanban_begin(ui: *mut cui_ctx, id: *const c_char);
    pub fn cui_kanban_card_begin(ui: *mut cui_ctx, card_id: c_int) -> bool;
    pub fn cui_kanban_card_end(ui: *mut cui_ctx);
    pub fn cui_kanban_column_begin_ex(ui: *mut cui_ctx, title: *const c_char, card_count: c_int, opts: *const cui_kanban_column_opts) -> bool;
    pub fn cui_kanban_column_end(ui: *mut cui_ctx);
    pub fn cui_kanban_end(ui: *mut cui_ctx, r#move: *mut cui_kanban_move) -> bool;
    pub fn cui_kbd(ui: *mut cui_ctx, keys: *const c_char);
    pub fn cui_key_action_down(ui: *mut cui_ctx, key: cui_key) -> bool;
    pub fn cui_key_down(ui: *mut cui_ctx, key: cui_key) -> bool;
    pub fn cui_key_mods(ui: *mut cui_ctx) -> c_int;
    pub fn cui_key_name(key: cui_key) -> *const c_char;
    pub fn cui_key_pressed(ui: *mut cui_ctx, key: cui_key) -> bool;
    pub fn cui_keymap_ex(ui: *mut cui_ctx, id: *const c_char, bindings: *const cui_keymap_binding, count: c_int, opts: *const cui_keymap_opts) -> cui_keymap_result;
    pub fn cui_knob_ex(ui: *mut cui_ctx, id: *const c_char, value: *mut f32, min: f32, max: f32, opts: *const cui_knob_opts) -> bool;
    pub fn cui_kv_editor_ex(ui: *mut cui_ctx, id: *const c_char, pairs: *mut cui_kv_pair, count: *mut c_int, capacity: c_int, opts: *const cui_kv_editor_opts) -> bool;
    pub fn cui_label(ui: *mut cui_ctx, text: *const c_char);
    pub fn cui_last_hovered(ui: *mut cui_ctx) -> bool;
    pub fn cui_last_id(ui: *mut cui_ctx) -> cui_id;
    pub fn cui_last_rect(ui: *mut cui_ctx) -> cui_rect;
    pub fn cui_level_meter_ex(ui: *mut cui_ctx, id: *const c_char, levels: *const f32, channels: c_int, opts: *const cui_level_meter_opts) -> bool;
    pub fn cui_line_chart_ex(ui: *mut cui_ctx, id: *const c_char, series: *const cui_series, count: c_int, opts: *const cui_chart_opts);
    pub fn cui_link(ui: *mut cui_ctx, text: *const c_char) -> bool;
    pub fn cui_list_item_ex(ui: *mut cui_ctx, title: *const c_char, opts: *const cui_list_item_opts) -> bool;
    pub fn cui_live_cursors_ex(ui: *mut cui_ctx, id: *const c_char, users: *const cui_live_user, count: c_int, opts: *const cui_live_cursors_opts);
    pub fn cui_loader_ex(ui: *mut cui_ctx, opts: *const cui_loader_opts);
    pub fn cui_log_append(buf: *mut cui_log_buffer, level: cui_log_level, fmt: *const c_char, ...);
    pub fn cui_log_append_text(buf: *mut cui_log_buffer, level: cui_log_level, time: f64, text: *const c_char, len: c_int);
    pub fn cui_log_clear(buf: *mut cui_log_buffer);
    pub fn cui_log_get(buf: *const cui_log_buffer, i: c_int, text: *mut *const c_char) -> *const cui_log_line;
    pub fn cui_log_init(buf: *mut cui_log_buffer, lines: *mut cui_log_line, line_cap: c_int, text: *mut c_char, text_cap: usize);
    pub fn cui_log_view_ex(ui: *mut cui_ctx, id: *const c_char, buf: *mut cui_log_buffer, opts: *const cui_log_view_opts);
    pub fn cui_make_id(ui: *mut cui_ctx, str: *const c_char) -> cui_id;
    pub fn cui_markdown_apply_task(text: *mut c_char, result: *const cui_markdown_result) -> bool;
    pub fn cui_markdown_ex(ui: *mut cui_ctx, id: *const c_char, text: *const c_char, opts: *const cui_markdown_opts) -> cui_markdown_result;
    pub fn cui_measure_text(ui: *mut cui_ctx, font: cui_font, size: f32, text: *const c_char, len: c_int) -> cui_text_metrics;
    pub fn cui_menu_bar_begin(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_menu_bar_opts);
    pub fn cui_menu_bar_end(ui: *mut cui_ctx);
    pub fn cui_menu_bar_menu_begin(ui: *mut cui_ctx, label: *const c_char, opts: *const cui_menu_bar_menu_opts) -> bool;
    pub fn cui_menu_bar_menu_end(ui: *mut cui_ctx);
    pub fn cui_menu_begin(ui: *mut cui_ctx, label: *const c_char, opts: *const cui_menu_opts) -> bool;
    pub fn cui_menu_end(ui: *mut cui_ctx);
    pub fn cui_menu_item_ex(ui: *mut cui_ctx, label: *const c_char, opts: *const cui_menu_item_opts) -> bool;
    pub fn cui_menu_label(ui: *mut cui_ctx, text: *const c_char);
    pub fn cui_menu_separator(ui: *mut cui_ctx);
    pub fn cui_meter(ui: *mut cui_ctx, label: *const c_char, used: f32, total: f32, unit: *const c_char);
    pub fn cui_metric_ex(ui: *mut cui_ctx, label: *const c_char, value: *const c_char, opts: *const cui_metric_opts);
    pub fn cui_mix(a: cui_color, b: cui_color, t: f32) -> cui_color;
    pub fn cui_model_picker_ex(ui: *mut cui_ctx, id: *const c_char, models: *const cui_model, count: c_int, selected: *mut c_int, opts: *const cui_model_picker_opts) -> bool;
    pub fn cui_money_input_ex(ui: *mut cui_ctx, id: *const c_char, value: *mut f64, opts: *const cui_money_opts) -> bool;
    pub fn cui_month_calendar_ex(ui: *mut cui_ctx, id: *const c_char, month: *mut cui_date, events: *const cui_month_event, count: c_int, opts: *const cui_month_opts) -> cui_month_result;
    pub fn cui_mouse_clicked(ui: *mut cui_ctx, b: cui_mouse_button) -> bool;
    pub fn cui_mouse_down(ui: *mut cui_ctx, b: cui_mouse_button) -> bool;
    pub fn cui_mouse_pos(ui: *mut cui_ctx) -> cui_vec2;
    pub fn cui_multi_select_ex(ui: *mut cui_ctx, id: *const c_char, items: *const *const c_char, count: c_int, selected: *mut bool, opts: *const cui_multi_select_opts) -> bool;
    pub fn cui_muted(ui: *mut cui_ctx, text: *const c_char);
    pub fn cui_nav_item_ex(ui: *mut cui_ctx, label: *const c_char, opts: *const cui_nav_opts) -> bool;
    pub fn cui_nav_section(ui: *mut cui_ctx, title: *const c_char);
    pub fn cui_needs_redraw(ui: *mut cui_ctx) -> bool;
    pub fn cui_next_wakeup(ui: *mut cui_ctx) -> f32;
    pub fn cui_node_begin_ex(ui: *mut cui_ctx, node_id: c_int, x: *mut f32, y: *mut f32, title: *const c_char, opts: *const cui_node_opts) -> bool;
    pub fn cui_node_content_begin(ui: *mut cui_ctx);
    pub fn cui_node_content_end(ui: *mut cui_ctx);
    pub fn cui_node_deleted(ui: *mut cui_ctx, node_id: *mut c_int) -> bool;
    pub fn cui_node_editor_begin_ex(ui: *mut cui_ctx, id: *const c_char, view: *mut cui_node_view, opts: *const cui_node_editor_opts) -> bool;
    pub fn cui_node_editor_end(ui: *mut cui_ctx);
    pub fn cui_node_end(ui: *mut cui_ctx);
    pub fn cui_node_input_ex(ui: *mut cui_ctx, pin_id: c_int, label: *const c_char, opts: *const cui_pin_opts) -> bool;
    pub fn cui_node_link(ui: *mut cui_ctx, link_id: c_int, from_pin: c_int, to_pin: c_int) -> bool;
    pub fn cui_node_link_created(ui: *mut cui_ctx, from_pin: *mut c_int, to_pin: *mut c_int) -> bool;
    pub fn cui_node_link_removed(ui: *mut cui_ctx, link_id: *mut c_int) -> bool;
    pub fn cui_node_output_ex(ui: *mut cui_ctx, pin_id: c_int, label: *const c_char, opts: *const cui_pin_opts) -> bool;
    pub fn cui_now_playing_ex(ui: *mut cui_ctx, id: *const c_char, np: *mut cui_now_playing, opts: *const cui_now_playing_opts) -> c_int;
    pub fn cui_number_ex(ui: *mut cui_ctx, id: *const c_char, value: *mut f64, min: f64, max: f64, opts: *const cui_number_opts) -> bool;
    pub fn cui_number_roll_ex(ui: *mut cui_ctx, id: *const c_char, text: *const c_char, opts: *const cui_text_fx_opts);
    pub fn cui_oklch(l: f32, c: f32, h_degrees: f32, alpha: f32) -> cui_color;
    pub fn cui_option_action_ex(ui: *mut cui_ctx, label: *const c_char, items: *const *const c_char, count: c_int, index: *mut c_int, icon: *const c_char, opts: *const cui_option_action_opts) -> c_int;
    pub fn cui_otp_input(ui: *mut cui_ctx, id: *const c_char, code: *mut c_char, length: c_int) -> bool;
    pub fn cui_pagination(ui: *mut cui_ctx, id: *const c_char, page: *mut c_int, page_count: c_int) -> bool;
    pub fn cui_palette_strip_ex(ui: *mut cui_ctx, label: *const c_char, colors: *mut cui_color, locked: *mut bool, count: c_int, opts: *const cui_palette_strip_opts) -> c_int;
    pub fn cui_password_strength(ui: *mut cui_ctx, password: *const c_char) -> c_int;
    pub fn cui_path_bar_ex(ui: *mut cui_ctx, id: *const c_char, segments: *const *const c_char, count: c_int, opts: *const cui_path_bar_opts) -> cui_path_bar_result;
    pub fn cui_path_bar_menu_begin(ui: *mut cui_ctx, id: *const c_char, segment: *mut c_int) -> bool;
    pub fn cui_path_bar_menu_end(ui: *mut cui_ctx);
    pub fn cui_path_has_extension(path: *const c_char, accept: *const c_char) -> bool;
    pub fn cui_pattern_meter_ex(ui: *mut cui_ctx, id: *const c_char, parts: *const cui_meter_part, count: c_int, opts: *const cui_pattern_meter_opts) -> c_int;
    pub fn cui_pinch_region(ui: *mut cui_ctx, id: cui_id, rect: cui_rect);
    pub fn cui_pinch_take(ui: *mut cui_ctx, id: cui_id, scale: *mut f32) -> bool;
    pub fn cui_pipeline_ex(ui: *mut cui_ctx, id: *const c_char, stages: *const *const c_char, stage_count: c_int, jobs: *const cui_pipeline_job, job_count: c_int, opts: *const cui_pipeline_opts) -> cui_pipeline_result;
    pub fn cui_pop_click_on_press(ui: *mut cui_ctx);
    pub fn cui_pop_clip(ui: *mut cui_ctx);
    pub fn cui_pop_disabled(ui: *mut cui_ctx);
    pub fn cui_pop_focus_scope(ui: *mut cui_ctx);
    pub fn cui_pop_id(ui: *mut cui_ctx);
    pub fn cui_popover_begin(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_popover_opts) -> bool;
    pub fn cui_popover_close(ui: *mut cui_ctx, id: *const c_char);
    pub fn cui_popover_end(ui: *mut cui_ctx);
    pub fn cui_popover_is_open(ui: *mut cui_ctx, id: *const c_char) -> bool;
    pub fn cui_popover_open(ui: *mut cui_ctx, id: *const c_char);
    pub fn cui_popover_toggle(ui: *mut cui_ctx, id: *const c_char);
    pub fn cui_presence(ui: *mut cui_ctx, id: *const c_char, users: *const cui_presence_user, count: c_int, max_visible: c_int, size: f32);
    pub fn cui_presence_pill_ex(ui: *mut cui_ctx, id: *const c_char, users: *const cui_live_user, count: c_int, opts: *const cui_presence_pill_opts);
    pub fn cui_problems_ex(ui: *mut cui_ctx, id: *const c_char, diags: *const cui_diagnostic, count: c_int, opts: *const cui_problems_opts) -> cui_problems_result;
    pub fn cui_progress_ex(ui: *mut cui_ctx, value: f32, opts: *const cui_progress_opts);
    pub fn cui_progress_ring(ui: *mut cui_ctx, label: *const c_char, value: f32, size: f32);
    pub fn cui_prompt_suggestions_ex(ui: *mut cui_ctx, id: *const c_char, items: *const cui_prompt_suggestion, count: c_int, opts: *const cui_prompt_suggestions_opts) -> c_int;
    pub fn cui_prop_bool_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut bool, opts: *const cui_prop_opts) -> bool;
    pub fn cui_prop_color_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut cui_color, opts: *const cui_prop_opts) -> bool;
    pub fn cui_prop_enum_ex(ui: *mut cui_ctx, label: *const c_char, items: *const *const c_char, count: c_int, index: *mut c_int, opts: *const cui_prop_opts) -> bool;
    pub fn cui_prop_float_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut f32, opts: *const cui_prop_opts) -> bool;
    pub fn cui_prop_int_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut c_int, opts: *const cui_prop_opts) -> bool;
    pub fn cui_prop_text_ex(ui: *mut cui_ctx, label: *const c_char, buf: *mut c_char, cap: usize, opts: *const cui_prop_opts) -> bool;
    pub fn cui_prop_vec_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut f32, components: c_int, opts: *const cui_prop_opts) -> bool;
    pub fn cui_push_click_on_press(ui: *mut cui_ctx, enabled: bool);
    pub fn cui_push_clip(ui: *mut cui_ctx, r: cui_rect);
    pub fn cui_push_disabled(ui: *mut cui_ctx, disabled: bool);
    pub fn cui_push_focus_scope(ui: *mut cui_ctx, id: cui_id, active: bool);
    pub fn cui_push_id(ui: *mut cui_ctx, str: *const c_char);
    pub fn cui_push_id_int(ui: *mut cui_ctx, value: c_int);
    pub fn cui_query_builder_ex(ui: *mut cui_ctx, id: *const c_char, fields: *const cui_query_field, field_count: c_int, nodes: *mut cui_query_node, count: *mut c_int, capacity: c_int, opts: *const cui_query_opts) -> bool;
    pub fn cui_query_match(fields: *const cui_query_field, field_count: c_int, nodes: *const cui_query_node, count: c_int, values: *const *const c_char) -> bool;
    pub fn cui_query_op_name(r#type: cui_query_type, op: c_int) -> *const c_char;
    pub fn cui_query_text(fields: *const cui_query_field, field_count: c_int, nodes: *const cui_query_node, count: c_int, out: *mut c_char, cap: usize) -> usize;
    pub fn cui_radar_chart_ex(ui: *mut cui_ctx, id: *const c_char, series: *const cui_series, count: c_int, axes: *const *const c_char, axis_count: c_int, opts: *const cui_radar_opts) -> c_int;
    pub fn cui_radial_gauge_ex(ui: *mut cui_ctx, id: *const c_char, value: f32, min: f32, max: f32, opts: *const cui_radial_gauge_opts);
    pub fn cui_radio_cards_ex(ui: *mut cui_ctx, id: *const c_char, choices: *const cui_choice, count: c_int, index: *mut c_int, opts: *const cui_radio_cards_opts) -> bool;
    pub fn cui_radio_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut c_int, option: c_int, opts: *const cui_check_opts) -> bool;
    pub fn cui_radio_group(ui: *mut cui_ctx, id: *const c_char, items: *const *const c_char, count: c_int, index: *mut c_int) -> bool;
    pub fn cui_range_calendar(ui: *mut cui_ctx, id: *const c_char, range: *mut cui_date_range, months: c_int) -> bool;
    pub fn cui_range_slider(ui: *mut cui_ctx, label: *const c_char, lo: *mut f32, hi: *mut f32, min: f32, max: f32) -> bool;
    pub fn cui_rating(ui: *mut cui_ctx, id: *const c_char, value: *mut c_int, max: c_int) -> bool;
    pub fn cui_ratio_slider_ex(ui: *mut cui_ctx, first: *const c_char, second: *const c_char, ratio: *mut f32, opts: *const cui_ratio_slider_opts) -> bool;
    pub fn cui_reactions(ui: *mut cui_ctx, id: *const c_char, items: *mut cui_reaction, count: c_int) -> c_int;
    pub fn cui_readout_ex(ui: *mut cui_ctx, label: *const c_char, value: *const c_char, opts: *const cui_readout_opts);
    pub fn cui_reasoning_begin(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_reasoning_opts) -> bool;
    pub fn cui_reasoning_end(ui: *mut cui_ctx);
    pub fn cui_regex_search(pattern: *const c_char, flags: c_int, text: *const c_char, len: c_int, from: c_int, m: *mut cui_regex_match, error: *mut *const c_char) -> c_int;
    pub fn cui_regex_tester_ex(ui: *mut cui_ctx, id: *const c_char, pattern: *mut c_char, pattern_cap: usize, text: *mut c_char, text_cap: usize, opts: *const cui_regex_tester_opts) -> cui_regex_tester_result;
    pub fn cui_reorder_begin(ui: *mut cui_ctx, id: *const c_char, order: *mut c_int, count: c_int);
    pub fn cui_reorder_end(ui: *mut cui_ctx) -> bool;
    pub fn cui_reorder_item_begin(ui: *mut cui_ctx, position: c_int);
    pub fn cui_reorder_item_end(ui: *mut cui_ctx);
    pub fn cui_request_bar_ex(ui: *mut cui_ctx, id: *const c_char, method: *mut c_int, url: *mut c_char, cap: usize, opts: *const cui_request_bar_opts) -> cui_request_bar_result;
    pub fn cui_request_component_focus(ui: *mut cui_ctx, id: cui_id);
    pub fn cui_request_redraw(ui: *mut cui_ctx);
    pub fn cui_request_wakeup(ui: *mut cui_ctx, seconds: f32);
    pub fn cui_response_actions_ex(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_response_actions_opts) -> c_int;
    pub fn cui_response_status(ui: *mut cui_ctx, status: c_int, seconds: f64, bytes: f64);
    pub fn cui_result_card_ex(ui: *mut cui_ctx, id: *const c_char, image: cui_texture, title: *const c_char, opts: *const cui_result_card_opts) -> bool;
    pub fn cui_row_begin(ui: *mut cui_ctx, opts: *const cui_box) -> cui_id;
    pub fn cui_ruler_slider_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut f32, min: f32, max: f32, opts: *const cui_ruler_opts) -> bool;
    pub fn cui_sankey_ex(ui: *mut cui_ctx, id: *const c_char, nodes: *const *const c_char, node_count: c_int, links: *const cui_sankey_link, link_count: c_int, opts: *const cui_sankey_opts) -> c_int;
    pub fn cui_scatter_chart_ex(ui: *mut cui_ctx, id: *const c_char, series: *const cui_scatter_series, count: c_int, opts: *const cui_scatter_opts) -> c_int;
    pub fn cui_schedule_picker_ex(ui: *mut cui_ctx, id: *const c_char, cron: *mut c_char, cap: usize, opts: *const cui_schedule_opts) -> cui_schedule_result;
    pub fn cui_scroll_begin(ui: *mut cui_ctx, opts: *const cui_scroll_opts);
    pub fn cui_scroll_end(ui: *mut cui_ctx);
    pub fn cui_scroll_reveal(ui: *mut cui_ctx, scroll_id: *const c_char, row: cui_id);
    pub fn cui_scroll_to(ui: *mut cui_ctx, scroll_id: *const c_char, y: f32);
    pub fn cui_scrub_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut f32, min: f32, max: f32, opts: *const cui_scrub_opts) -> bool;
    pub fn cui_search_ex(ui: *mut cui_ctx, id: *const c_char, buf: *mut c_char, cap: usize, opts: *const cui_input_opts) -> c_int;
    pub fn cui_secondary(ui: *mut cui_ctx, text: *const c_char);
    pub fn cui_seed_field_ex(ui: *mut cui_ctx, label: *const c_char, seed: *mut u32, locked: *mut bool, opts: *const cui_seed_field_opts) -> c_int;
    pub fn cui_segmented_ex(ui: *mut cui_ctx, id: *const c_char, items: *const *const c_char, count: c_int, index: *mut c_int, opts: *const cui_segmented_opts) -> bool;
    pub fn cui_select_ex(ui: *mut cui_ctx, id: *const c_char, items: *const *const c_char, count: c_int, index: *mut c_int, opts: *const cui_select_opts) -> bool;
    pub fn cui_selection_bar_ex(ui: *mut cui_ctx, id: *const c_char, count: c_int, actions: *const cui_selection_action, action_count: c_int, opts: *const cui_selection_bar_opts) -> c_int;
    pub fn cui_selection_ring_ex(ui: *mut cui_ctx, color: cui_color, opts: *const cui_selection_ring_opts);
    pub fn cui_separator(ui: *mut cui_ctx);
    pub fn cui_set_accent(ui: *mut cui_ctx, accent: cui_accent);
    pub fn cui_set_click_on_press(ui: *mut cui_ctx, enabled: bool);
    pub fn cui_set_clipboard_text(ui: *mut cui_ctx, text: *const c_char);
    pub fn cui_set_cursor(ui: *mut cui_ctx, cursor: cui_cursor);
    pub fn cui_set_input_hook(ui: *mut cui_ctx, hook: cui_input_hook_fn, user: *mut c_void);
    pub fn cui_set_platform(ui: *mut cui_ctx, platform: *const cui_platform_iface);
    pub fn cui_set_reduced_motion(ui: *mut cui_ctx, reduced: bool);
    pub fn cui_set_renderer(ui: *mut cui_ctx, renderer: *const cui_renderer_iface);
    pub fn cui_set_strings(ui: *mut cui_ctx, strings: *const cui_strings);
    pub fn cui_set_theme(ui: *mut cui_ctx, mode: cui_theme_mode);
    pub fn cui_set_viewport(ui: *mut cui_ctx, width: f32, height: f32, scale: f32);
    pub fn cui_sheet_begin(ui: *mut cui_ctx, title: *const c_char, open: *mut bool, opts: *const cui_sheet_opts) -> bool;
    pub fn cui_sheet_end(ui: *mut cui_ctx);
    pub fn cui_shimmer_text_ex(ui: *mut cui_ctx, text: *const c_char, opts: *const cui_text_fx_opts);
    pub fn cui_shortcut(ui: *mut cui_ctx, mods: c_int, key: cui_key) -> bool;
    pub fn cui_shortcut_label(ui: *mut cui_ctx, combo: cui_key_combo) -> *const c_char;
    pub fn cui_shortcut_recorder_ex(ui: *mut cui_ctx, id: *const c_char, combo: *mut cui_key_combo, opts: *const cui_shortcut_recorder_opts) -> bool;
    pub fn cui_signature_clear(ui: *mut cui_ctx, id: *const c_char);
    pub fn cui_signature_pad_ex(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_signature_opts) -> bool;
    pub fn cui_signature_points(ui: *mut cui_ctx, id: *const c_char, points: *mut *const cui_vec2, stroke_ends: *mut *const c_int, stroke_count: *mut c_int) -> c_int;
    pub fn cui_skeleton(ui: *mut cui_ctx, width: cui_size, height: f32);
    pub fn cui_skeleton_group_begin_ex(ui: *mut cui_ctx, opts: *const cui_skeleton_group_opts);
    pub fn cui_skeleton_group_end(ui: *mut cui_ctx);
    pub fn cui_slider_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut f32, min: f32, max: f32, opts: *const cui_slider_opts) -> bool;
    pub fn cui_source_list(ui: *mut cui_ctx, id: *const c_char, sources: *const cui_source, count: c_int) -> c_int;
    pub fn cui_spacer(ui: *mut cui_ctx);
    pub fn cui_sparkline(ui: *mut cui_ctx, values: *const f32, count: c_int, width: cui_size, height: f32, color: cui_color);
    pub fn cui_speed_dial_ex(ui: *mut cui_ctx, id: *const c_char, actions: *const cui_speed_action, count: c_int, opts: *const cui_speed_dial_opts) -> c_int;
    pub fn cui_spinner_ex(ui: *mut cui_ctx, size: f32, opts: *const cui_spinner_opts);
    pub fn cui_split_bar_ex(ui: *mut cui_ctx, id: *const c_char, items: *const cui_viz_item, count: c_int, opts: *const cui_split_bar_opts) -> c_int;
    pub fn cui_split_begin(ui: *mut cui_ctx, id: *const c_char, ratio: *mut f32, opts: *const cui_split_opts);
    pub fn cui_split_button_ex(ui: *mut cui_ctx, label: *const c_char, items: *const *const c_char, count: c_int, opts: *const cui_split_button_opts) -> c_int;
    pub fn cui_split_end(ui: *mut cui_ctx);
    pub fn cui_split_next(ui: *mut cui_ctx);
    pub fn cui_spotlight_begin(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_spotlight_opts);
    pub fn cui_spotlight_end(ui: *mut cui_ctx);
    pub fn cui_stack_trace_ex(ui: *mut cui_ctx, id: *const c_char, frames: *const cui_stack_frame, count: c_int, opts: *const cui_stack_trace_opts) -> cui_stack_trace_result;
    pub fn cui_state(ui: *mut cui_ctx, id: cui_id, size: usize) -> *mut c_void;
    pub fn cui_state_on_free(ui: *mut cui_ctx, id: cui_id, r#fn: Option<unsafe extern "C" fn(*mut cui_ctx, *mut c_void)>);
    pub fn cui_status_bar_begin(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_status_bar_opts);
    pub fn cui_status_bar_end(ui: *mut cui_ctx);
    pub fn cui_status_bar_item_ex(ui: *mut cui_ctx, label: *const c_char, opts: *const cui_status_item_opts) -> bool;
    pub fn cui_status_bar_progress_ex(ui: *mut cui_ctx, value: f32, opts: *const cui_status_progress_opts);
    pub fn cui_status_bar_spacer(ui: *mut cui_ctx);
    pub fn cui_status_bar_text_ex(ui: *mut cui_ctx, text: *const c_char, opts: *const cui_status_item_opts);
    pub fn cui_status_button_ex(ui: *mut cui_ctx, label: *const c_char, status: cui_status, opts: *const cui_status_button_opts) -> bool;
    pub fn cui_status_spinner_ex(ui: *mut cui_ctx, id: *const c_char, status: cui_status, opts: *const cui_status_spinner_opts) -> bool;
    pub fn cui_status_tag_ex(ui: *mut cui_ctx, label: *const c_char, status: cui_tag_status, opts: *const cui_status_tag_opts) -> bool;
    pub fn cui_step_slider_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut c_int, min: c_int, max: c_int, opts: *const cui_step_slider_opts) -> c_int;
    pub fn cui_stepper(ui: *mut cui_ctx, steps: *const *const c_char, count: c_int, current: c_int);
    pub fn cui_sw_create() -> *mut cui_sw_renderer;
    pub fn cui_sw_destroy(r: *mut cui_sw_renderer);
    pub fn cui_sw_iface(r: *mut cui_sw_renderer) -> cui_renderer_iface;
    pub fn cui_sw_last_damage(r: *const cui_sw_renderer, x: *mut c_int, y: *mut c_int, w: *mut c_int, h: *mut c_int) -> bool;
    pub fn cui_sw_render(r: *mut cui_sw_renderer, dd: *const cui_draw_data, pixels: *mut c_void, width: c_int, height: c_int, stride: c_int, format: cui_sw_format);
    pub fn cui_sw_set_incremental(r: *mut cui_sw_renderer, on: bool);
    pub fn cui_sw_set_threads(r: *mut cui_sw_renderer, threads: c_int);
    pub fn cui_swipe_item_begin(ui: *mut cui_ctx, id: *const c_char, left: *const cui_swipe_action, left_count: c_int, right: *const cui_swipe_action, right_count: c_int);
    pub fn cui_swipe_item_end(ui: *mut cui_ctx) -> c_int;
    pub fn cui_switch_ex(ui: *mut cui_ctx, label: *const c_char, value: *mut bool, opts: *const cui_check_opts) -> bool;
    pub fn cui_tab_bar_ex(ui: *mut cui_ctx, id: *const c_char, items: *const cui_tab_bar_item, count: c_int, selected: *mut c_int, opts: *const cui_tab_bar_opts) -> bool;
    pub fn cui_table_begin_ex(ui: *mut cui_ctx, id: *const c_char, columns: *const cui_table_column, column_count: c_int, opts: *const cui_table_opts) -> bool;
    pub fn cui_table_cell(ui: *mut cui_ctx);
    pub fn cui_table_cell_text(ui: *mut cui_ctx, text: *const c_char);
    pub fn cui_table_cell_textf(ui: *mut cui_ctx, fmt: *const c_char, ...);
    pub fn cui_table_end(ui: *mut cui_ctx);
    pub fn cui_table_group_row_ex(ui: *mut cui_ctx, open: *mut bool, opts: *const cui_table_group_row_opts) -> bool;
    pub fn cui_table_reveal_row(ui: *mut cui_ctx, row: c_int);
    pub fn cui_table_row(ui: *mut cui_ctx, selected: bool) -> bool;
    pub fn cui_tabs_ex(ui: *mut cui_ctx, id: *const c_char, items: *const *const c_char, count: c_int, index: *mut c_int, opts: *const cui_tabs_opts) -> bool;
    pub fn cui_tag_input_ex(ui: *mut cui_ctx, id: *const c_char, buf: *mut c_char, cap: usize, opts: *const cui_tag_opts) -> bool;
    pub fn cui_terminal_clear(t: *mut cui_terminal_buffer);
    pub fn cui_terminal_ex(ui: *mut cui_ctx, id: *const c_char, t: *mut cui_terminal_buffer, opts: *const cui_terminal_opts) -> cui_terminal_result;
    pub fn cui_terminal_init(t: *mut cui_terminal_buffer, text: *mut c_char, text_cap: usize, lines: *mut cui_terminal_line, line_cap: c_int);
    pub fn cui_terminal_printf(t: *mut cui_terminal_buffer, fmt: *const c_char, ...);
    pub fn cui_terminal_write(t: *mut cui_terminal_buffer, data: *const c_char, len: c_int);
    pub fn cui_test_explorer_ex(ui: *mut cui_ctx, id: *const c_char, items: *const cui_test_item, count: c_int, opts: *const cui_test_explorer_opts) -> cui_test_explorer_result;
    pub fn cui_text_ex(ui: *mut cui_ctx, text: *const c_char, opts: *const cui_text_opts);
    pub fn cui_text_reveal_ex(ui: *mut cui_ctx, id: *const c_char, text: *const c_char, opts: *const cui_text_fx_opts);
    pub fn cui_textarea_ex(ui: *mut cui_ctx, id: *const c_char, buf: *mut c_char, cap: usize, opts: *const cui_input_opts) -> c_int;
    pub fn cui_textf(ui: *mut cui_ctx, fmt: *const c_char, ...);
    pub fn cui_theme_get(ui: *mut cui_ctx) -> *mut cui_theme;
    pub fn cui_theme_switcher(ui: *mut cui_ctx, mode: *mut c_int, with_system: bool) -> bool;
    pub fn cui_theme_toggle(ui: *mut cui_ctx) -> bool;
    pub fn cui_ticker_ex(ui: *mut cui_ctx, id: *const c_char, items: *const cui_ticker_item, count: c_int, opts: *const cui_ticker_opts);
    pub fn cui_time(ui: *mut cui_ctx) -> f64;
    pub fn cui_time_dial(ui: *mut cui_ctx, id: *const c_char, hour: *mut c_int, minute: *mut c_int, size: f32) -> bool;
    pub fn cui_time_histogram_ex(ui: *mut cui_ctx, id: *const c_char, start: f64, bucket_seconds: f64, buckets: c_int, series: *const cui_histogram_series, series_count: c_int, sel_start: *mut f64, sel_end: *mut f64, opts: *const cui_time_histogram_opts) -> cui_time_histogram_result;
    pub fn cui_time_picker_ex(ui: *mut cui_ctx, id: *const c_char, hour: *mut c_int, minute: *mut c_int, opts: *const cui_time_opts) -> bool;
    pub fn cui_timeline_editor_ex(ui: *mut cui_ctx, id: *const c_char, tracks: *mut cui_timeline_track, count: c_int, time: *mut f32, opts: *const cui_timeline_editor_opts) -> cui_timeline_editor_result;
    pub fn cui_timeline_item_ex(ui: *mut cui_ctx, title: *const c_char, opts: *const cui_timeline_opts);
    pub fn cui_title_bar_begin(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_title_bar_opts);
    pub fn cui_title_bar_end(ui: *mut cui_ctx);
    pub fn cui_title_bar_hit_test(ui: *mut cui_ctx, x: f32, y: f32) -> cui_title_bar_hit;
    pub fn cui_toast_action_clicked(ui: *mut cui_ctx, handle: c_int) -> bool;
    pub fn cui_toast_dismiss(ui: *mut cui_ctx, handle: c_int);
    pub fn cui_toast_ex(ui: *mut cui_ctx, title: *const c_char, opts: *const cui_toast_opts) -> c_int;
    pub fn cui_toc(ui: *mut cui_ctx, scroll_id: *const c_char, items: *const cui_toc_item, count: c_int) -> c_int;
    pub fn cui_toc_anchor(ui: *mut cui_ctx, anchor: *const c_char);
    pub fn cui_toggle_group_ex(ui: *mut cui_ctx, id: *const c_char, labels: *const *const c_char, count: c_int, values: *mut bool, opts: *const cui_toggle_group_opts) -> bool;
    pub fn cui_token_color(ui: *mut cui_ctx, token: cui_token) -> cui_color;
    pub fn cui_tool_call_ex(ui: *mut cui_ctx, id: *const c_char, name: *const c_char, opts: *const cui_tool_call_opts);
    pub fn cui_toolbar_begin(ui: *mut cui_ctx, id: *const c_char, opts: *const cui_toolbar_opts);
    pub fn cui_toolbar_button_ex(ui: *mut cui_ctx, icon: *const c_char, opts: *const cui_tool_opts) -> bool;
    pub fn cui_toolbar_cycle_ex(ui: *mut cui_ctx, id: *const c_char, items: *const *const c_char, count: c_int, index: *mut c_int, opts: *const cui_tool_opts) -> bool;
    pub fn cui_toolbar_end(ui: *mut cui_ctx);
    pub fn cui_toolbar_group_begin(ui: *mut cui_ctx);
    pub fn cui_toolbar_group_end(ui: *mut cui_ctx);
    pub fn cui_toolbar_primary_ex(ui: *mut cui_ctx, icon: *const c_char, opts: *const cui_tool_opts) -> bool;
    pub fn cui_toolbar_radio_ex(ui: *mut cui_ctx, id: *const c_char, icons: *const *const c_char, count: c_int, index: *mut c_int, opts: *const cui_toolbar_radio_opts) -> bool;
    pub fn cui_toolbar_separator(ui: *mut cui_ctx);
    pub fn cui_toolbar_spacer(ui: *mut cui_ctx);
    pub fn cui_tooltip(ui: *mut cui_ctx, text: *const c_char);
    pub fn cui_touch_count(ui: *mut cui_ctx) -> c_int;
    pub fn cui_touch_down(ui: *mut cui_ctx, finger: c_int) -> bool;
    pub fn cui_touch_pos(ui: *mut cui_ctx, finger: c_int) -> cui_vec2;
    pub fn cui_touch_pressed(ui: *mut cui_ctx, finger: c_int) -> bool;
    pub fn cui_touch_released(ui: *mut cui_ctx, finger: c_int) -> bool;
    pub fn cui_tour_ex(ui: *mut cui_ctx, id: *const c_char, steps: *const cui_tour_step, count: c_int, step: *mut c_int, opts: *const cui_tour_opts) -> c_int;
    pub fn cui_trace_sort(spans: *mut cui_trace_span, count: c_int);
    pub fn cui_trace_span_rect(ui: *mut cui_ctx, trace: cui_id, span: *const cui_trace_span) -> cui_rect;
    pub fn cui_trace_view_ex(ui: *mut cui_ctx, id: *const c_char, tracks: *mut cui_trace_track, track_count: c_int, spans: *const cui_trace_span, span_count: c_int, view: *mut cui_trace_view, selected: *mut c_int, opts: *const cui_trace_opts) -> cui_trace_result;
    pub fn cui_tree_begin(ui: *mut cui_ctx, label: *const c_char, open: *mut bool, opts: *const cui_tree_opts) -> bool;
    pub fn cui_tree_cell(ui: *mut cui_ctx, label: *const c_char, depth: c_int, has_children: bool, open: *mut bool, icon: *const c_char) -> bool;
    pub fn cui_tree_clicked(ui: *mut cui_ctx) -> bool;
    pub fn cui_tree_end(ui: *mut cui_ctx);
    pub fn cui_tree_move(nodes: *mut cui_tree_node, node_count: c_int, root: c_int, r#move: *const c_int, move_count: c_int, target: c_int, r#where: c_int) -> c_int;
    pub fn cui_tree_sort(nodes: *mut cui_tree_node, node_count: c_int, root: c_int, cmp: Option<unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int>, user: *mut c_void) -> c_int;
    pub fn cui_tree_table_begin_ex(ui: *mut cui_ctx, id: *const c_char, columns: *const cui_grid_column, column_count: c_int, nodes: *mut cui_tree_node, node_count: c_int, opts: *const cui_tree_table_opts);
    pub fn cui_tree_table_depth(ui: *mut cui_ctx) -> c_int;
    pub fn cui_tree_table_end(ui: *mut cui_ctx) -> cui_tree_table_events;
    pub fn cui_tree_table_menu_begin(ui: *mut cui_ctx, id: *const c_char, node: *mut c_int) -> bool;
    pub fn cui_tree_table_menu_end(ui: *mut cui_ctx);
    pub fn cui_tree_table_name(ui: *mut cui_ctx, label: *const c_char, icon: *const c_char);
    pub fn cui_tree_table_row(ui: *mut cui_ctx) -> c_int;
    pub fn cui_treemap_ex(ui: *mut cui_ctx, id: *const c_char, items: *const cui_viz_item, count: c_int, opts: *const cui_treemap_opts) -> c_int;
    pub fn cui_typewriter_ex(ui: *mut cui_ctx, id: *const c_char, text: *const c_char, opts: *const cui_text_fx_opts) -> bool;
    pub fn cui_typing_indicator(ui: *mut cui_ctx, name: *const c_char);
    pub fn cui_uptime_ex(ui: *mut cui_ctx, id: *const c_char, services: *const cui_uptime_service, count: c_int, opts: *const cui_uptime_opts) -> cui_uptime_result;
    pub fn cui_url_params(url: *const c_char, pairs: *mut cui_kv_pair, cap: c_int) -> c_int;
    pub fn cui_url_set_params(url: *mut c_char, cap: usize, pairs: *const cui_kv_pair, count: c_int) -> bool;
    pub fn cui_user_menu_begin(ui: *mut cui_ctx, name: *const c_char, opts: *const cui_user_menu_opts) -> bool;
    pub fn cui_user_menu_end(ui: *mut cui_ctx);
    pub fn cui_veil_begin_ex(ui: *mut cui_ctx, id: *const c_char, revealed: *mut bool, opts: *const cui_veil_opts) -> bool;
    pub fn cui_veil_end(ui: *mut cui_ctx);
    pub fn cui_viewport_size(ui: *mut cui_ctx) -> cui_vec2;
    pub fn cui_virtual_list_begin(ui: *mut cui_ctx, id: *const c_char, count: c_int, row_height: f32, height: cui_size, first: *mut c_int, last: *mut c_int);
    pub fn cui_virtual_list_end(ui: *mut cui_ctx);
    pub fn cui_voice_note_ex(ui: *mut cui_ctx, id: *const c_char, note: *mut cui_voice_note, opts: *const cui_voice_note_opts) -> c_int;
    pub fn cui_voice_orb_ex(ui: *mut cui_ctx, id: *const c_char, state: cui_voice_state, level: f32, opts: *const cui_voice_orb_opts) -> bool;
    pub fn cui_voice_resample(levels: *const f32, count: c_int, out: *mut f32, columns: c_int) -> c_int;
    pub fn cui_voice_session_ex(ui: *mut cui_ctx, id: *const c_char, state: cui_voice_state, levels: *const f32, count: c_int, opts: *const cui_voice_session_opts) -> c_int;
    pub fn cui_voice_wave_ex(ui: *mut cui_ctx, id: *const c_char, levels: *const f32, count: c_int, opts: *const cui_voice_wave_opts) -> bool;
    pub fn cui_waffle_ex(ui: *mut cui_ctx, id: *const c_char, items: *const cui_viz_item, count: c_int, opts: *const cui_waffle_opts) -> c_int;
    pub fn cui_wants_keyboard(ui: *mut cui_ctx) -> bool;
    pub fn cui_wants_mouse(ui: *mut cui_ctx) -> bool;
    pub fn cui_waterfall_ex(ui: *mut cui_ctx, id: *const c_char, requests: *const cui_net_request, count: c_int, opts: *const cui_waterfall_opts) -> cui_waterfall_result;
    pub fn cui_waveform_ex(ui: *mut cui_ctx, id: *const c_char, peaks: *const f32, count: c_int, progress: *mut f32, opts: *const cui_waveform_opts) -> bool;
    pub fn cui_week_calendar_ex(ui: *mut cui_ctx, id: *const c_char, week_start: cui_date, events: *mut cui_cal_event, count: c_int, opts: *const cui_week_opts) -> c_int;
    pub fn cui_wheel_picker_ex(ui: *mut cui_ctx, id: *const c_char, items: *const *const c_char, count: c_int, index: *mut c_int, opts: *const cui_wheel_opts) -> bool;
    pub fn cui_wheel_region(ui: *mut cui_ctx, id: cui_id, rect: cui_rect);
    pub fn cui_wheel_take(ui: *mut cui_ctx, id: cui_id, delta: *mut cui_vec2) -> bool;
    pub fn cui_window_focused(ui: *mut cui_ctx) -> bool;
    pub fn cui_word_rotate_ex(ui: *mut cui_ctx, id: *const c_char, words: *const *const c_char, count: c_int, interval: f32, opts: *const cui_text_fx_opts);
    pub fn cui_write_png(path: *const c_char, rgba: *const c_void, width: c_int, height: c_int, stride: c_int) -> bool;
}
