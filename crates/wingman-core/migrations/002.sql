ALTER TABLE notifications ADD COLUMN blocked_reason TEXT;
ALTER TABLE notifications ADD COLUMN lateness_seconds INTEGER CHECK(lateness_seconds IS NULL OR lateness_seconds >= 0);
CREATE INDEX IF NOT EXISTS notification_outcome ON notifications(delivery_outcome, acknowledged_at);
