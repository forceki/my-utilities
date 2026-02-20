-- Add migration script here
CREATE TABLE formatter_numbering (
  id VARCHAR(50) NOT NULL COMMENT 'Example: inbound_receipts, sales_invoice',
  name VARCHAR(100) DEFAULT NULL COMMENT 'Document name',
  formatter VARCHAR(255) NOT NULL DEFAULT '{prefix}-{yyyy}-{mm}-{n}' COMMENT 'Pattern string',
  last_number INT NOT NULL DEFAULT 0 COMMENT 'Last used number',
  last_year VARCHAR(4) DEFAULT NULL,
  last_month VARCHAR(2) DEFAULT NULL,
  last_day VARCHAR(2) DEFAULT NULL,
  number_length INT NOT NULL DEFAULT 3 COMMENT 'Zero padding length, e.g., 3 becomes 001',
  reset_at VARCHAR(10) DEFAULT 'ym' COMMENT 'y = reset yearly, ym = monthly, d = daily',
  updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
  PRIMARY KEY (id)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
