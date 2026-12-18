// C interface of the LenEditor Rust core (apps/ios/len-ffi). Keep in sync with src/*.rs.
#pragma once
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef struct LenSession LenSession;
typedef struct LenPreview LenPreview;

// Session: document + command registry + history.
LenSession *len_session_new(void);
void len_session_free(LenSession *s);
bool len_set_exposure(LenSession *s, float stops);
float len_exposure(const LenSession *s);
// param: 0 exposure, 1 contrast, 2 temperature, 3 saturation
bool len_set_develop(LenSession *s, uint32_t param, float value);
float len_get_develop(const LenSession *s, uint32_t param);
void len_begin_gesture(LenSession *s);
void len_end_gesture(LenSession *s);
bool len_undo(LenSession *s);
bool len_redo(LenSession *s);
uint32_t len_history_len(const LenSession *s);

// GPU preview (wgpu on Metal) drawing into a UIView. Main thread only.
LenPreview *len_preview_new(void *ui_view, uint32_t width, uint32_t height);
void len_preview_free(LenPreview *p);
void len_preview_resize(LenPreview *p, uint32_t width, uint32_t height);
bool len_preview_set_photo(LenPreview *p, const uint8_t *rgba, size_t len, uint32_t width, uint32_t height);
bool len_preview_render(LenPreview *p, const LenSession *s);
