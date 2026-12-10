ALTER TABLE saga_apps ADD COLUMN active_snapshot_manifest_hash TEXT;
ALTER TABLE saga_apps ADD COLUMN active_snapshot_dir TEXT;

ALTER TABLE saga_apps ADD COLUMN pending_update_app_url TEXT;
ALTER TABLE saga_apps ADD COLUMN pending_update_manifest_hash TEXT;
ALTER TABLE saga_apps ADD COLUMN pending_update_manifest_json TEXT;

ALTER TABLE saga_apps DROP COLUMN active_snapshot_json;
ALTER TABLE saga_apps DROP COLUMN pending_update_json;
