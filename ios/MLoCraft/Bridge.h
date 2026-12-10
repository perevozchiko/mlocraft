#ifndef MLOCRAFT_BRIDGE_H
#define MLOCRAFT_BRIDGE_H
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
typedef struct Handle MLoCraftHandle;
MLoCraftHandle *mlocraft_open(const char *path, char **out_error);
void mlocraft_close(MLoCraftHandle *handle);
void mlocraft_string_free(char *value);
char *mlocraft_snapshot(const MLoCraftHandle *handle, int32_t year, uint32_t month, uint32_t day, char **out_error);
char *mlocraft_preview_file(const char *path, char **out_error);
bool mlocraft_import_file(MLoCraftHandle *handle, const char *source, char **out_error);
bool mlocraft_export_file(const MLoCraftHandle *handle, const char *destination, char **out_error);
MLoCraftHandle *mlocraft_restore_backup(const char *path, char **out_error);
bool mlocraft_create(MLoCraftHandle *handle, uint64_t parent, uint32_t kind, const char *title, char **out_error);
// parent 0 creates at the root; UINT64_MAX creates inside the Inbox, creating it if needed.
#define MLOCRAFT_INBOX_PARENT UINT64_MAX
bool mlocraft_create_task(MLoCraftHandle *handle, uint64_t parent, uint32_t kind, const char *title, uint64_t after_id, uint64_t *out_id, char **out_error);
char *mlocraft_capture_preview(const MLoCraftHandle *handle, const char *raw, char **out_error);
char *mlocraft_capture_preview_at(const MLoCraftHandle *handle, const char *raw, int32_t year, uint32_t month, uint32_t day, uint32_t hour, uint32_t minute, uint32_t second, char **out_error);
bool mlocraft_capture_create(MLoCraftHandle *handle, const char *json, char **out_error);
bool mlocraft_edit(MLoCraftHandle *handle, uint64_t id, const char *title, const char *notes, char **out_error);
bool mlocraft_edit_details(MLoCraftHandle *handle, uint64_t id, const char *title, const char *notes, bool has_due, int32_t year, uint32_t month, uint32_t day, char **out_error);
bool mlocraft_update_task(MLoCraftHandle *handle, uint64_t id, const char *json, char **out_error);
bool mlocraft_duplicate_task(MLoCraftHandle *handle, uint64_t id, uint64_t *out_id, char **out_error);
bool mlocraft_clone_from_template(MLoCraftHandle *handle, uint64_t id, uint32_t anchor, int32_t year, uint32_t month, uint32_t day, uint64_t *out_id, char **out_error);
bool mlocraft_duplicate_task_at(MLoCraftHandle *handle, uint64_t id, uint64_t target, bool as_child, uint64_t *out_id, char **out_error);
bool mlocraft_move_task(MLoCraftHandle *handle, uint64_t id, uint64_t parent, char **out_error);
bool mlocraft_move_tasks(MLoCraftHandle *handle, const uint64_t *ids, size_t count, uint64_t parent, char **out_error);
bool mlocraft_reorder_task(MLoCraftHandle *handle, uint64_t id, uint64_t target, bool before, char **out_error);
bool mlocraft_create_context(MLoCraftHandle *handle, const char *name, uint64_t *out_id, char **out_error);
bool mlocraft_add_default_flags(MLoCraftHandle *handle, char **out_error);
bool mlocraft_complete(MLoCraftHandle *handle, uint64_t id, int32_t year, uint32_t month, uint32_t day, char **out_error);
bool mlocraft_complete_with_actions(MLoCraftHandle *handle, uint64_t id, int32_t year, uint32_t month, uint32_t day, char **out_actions, char **out_error);
bool mlocraft_star(MLoCraftHandle *handle, uint64_t id, bool starred, char **out_error);
bool mlocraft_trash(MLoCraftHandle *handle, uint64_t id, int32_t year, uint32_t month, uint32_t day, char **out_error);
bool mlocraft_trash_many(MLoCraftHandle *handle, const uint64_t *ids, size_t count, int32_t year, uint32_t month, uint32_t day, char **out_error);
bool mlocraft_save_view(MLoCraftHandle *handle, const char *json, uint64_t *out_id, char **out_error);
bool mlocraft_delete_saved_view(MLoCraftHandle *handle, uint64_t id, char **out_error);
bool mlocraft_set_formatting_rules(MLoCraftHandle *handle, const char *json, char **out_error);
bool mlocraft_set_automations(MLoCraftHandle *handle, const char *json, char **out_error);
bool mlocraft_save_dashboard(MLoCraftHandle *handle, const char *json, uint64_t *out_id, char **out_error);
bool mlocraft_delete_dashboard(MLoCraftHandle *handle, uint64_t id, char **out_error);
bool mlocraft_move_task_to_pane(MLoCraftHandle *handle, uint64_t task, uint64_t dashboard, size_t pane, char **out_error);
bool mlocraft_empty_trash(MLoCraftHandle *handle, uint64_t *out_count, char **out_error);
bool mlocraft_archive_completed(MLoCraftHandle *handle, uint64_t *out_count, char **out_error);
bool mlocraft_archive_preview(const MLoCraftHandle *handle, const char *options_json, uint64_t *out_count, char **out_error);
bool mlocraft_archive_with_options(MLoCraftHandle *handle, const char *options_json, uint64_t *out_count, char **out_error);
char *mlocraft_sync_info(const MLoCraftHandle *handle, char **out_error);
bool mlocraft_set_context_place(MLoCraftHandle *handle, uint64_t id, double latitude, double longitude, uint32_t radius, char **out_error);
char *mlocraft_nearby_actions(const MLoCraftHandle *handle, double latitude, double longitude, int32_t year, uint32_t month, uint32_t day, char **out_error);
char *mlocraft_pending_changes(const MLoCraftHandle *handle, char **out_error);
char *mlocraft_pending_operations(const MLoCraftHandle *handle, char **out_error);
bool mlocraft_acknowledge_operations(MLoCraftHandle *handle, const char *op_ids_json, uint64_t server_cursor, char **out_error);
bool mlocraft_apply_remote_operations(MLoCraftHandle *handle, const char *operations_json, uint64_t server_cursor, bool pull_complete, uint64_t *out_skipped, char **out_error);
char *mlocraft_export_snapshot(const MLoCraftHandle *handle, char **out_error);
bool mlocraft_replace_snapshot(MLoCraftHandle *handle, const char *snapshot_json, uint64_t server_cursor, char **out_error);
bool mlocraft_set_device_id(MLoCraftHandle *handle, const char *device_id, char **out_error);
bool mlocraft_set_workspace_id(MLoCraftHandle *handle, const char *workspace_id, char **out_error);
bool mlocraft_undo(MLoCraftHandle *handle, char **out_error);
bool mlocraft_redo(MLoCraftHandle *handle, char **out_error);
bool mlocraft_can_undo(const MLoCraftHandle *handle);
bool mlocraft_can_redo(const MLoCraftHandle *handle);
#endif
