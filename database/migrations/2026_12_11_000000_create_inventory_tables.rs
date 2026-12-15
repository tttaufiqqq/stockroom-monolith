use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("suppliers", |table| {
            table.id();
            table.string("name");
            table.string("contact_email");
            table.string("contact_phone");
            table.integer("lead_time_days");
            table.check("suppliers_lead_time_check", col("lead_time_days").ge(0));
        })
        .await?;

    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name").unique();
        })
        .await?;

    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("sku").unique();
            table.string("name");
            table.foreign_id("category_id").constrained().restrict_on_delete();
            table.foreign_id("supplier_id").constrained().restrict_on_delete();
            table.decimal("unit_cost", 12, 2);
            table.decimal("unit_price", 12, 2);
            table.integer("reorder_point_override").nullable();
            table.integer("reorder_quantity");
            table.timestamp("created_at");
        })
        .await?;

    tx.schema()
        .create("stock_transactions", |table| {
            table.id();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table.enumeration("type", ["sale", "restock", "adjustment", "return"]);
            table.integer("quantity");
            table.string("reference_note").nullable();
            table.big_integer("created_by");
            table.foreign("created_by").references("users", "id").restrict_on_delete();
            table.timestamp("created_at");
            table.index(["product_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("stock_levels", |table| {
            table.big_integer("product_id").primary();
            table.foreign("product_id").references("products", "id").cascade_on_delete();
            table.integer("current_quantity").default(0);
            table.timestamp("last_updated");
            table.check("stock_levels_quantity_check", col("current_quantity").ge(0));
        })
        .await?;

    tx.schema()
        .create("sales_velocity", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.date("period_start");
            table.date("period_end");
            table.decimal("avg_daily_sales", 12, 2);
            table.unique(["product_id", "period_start", "period_end"]);
        })
        .await?;

    tx.schema()
        .create("reorder_alerts", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.timestamp("triggered_at");
            table.integer("suggested_quantity");
            table.enumeration("status", ["open", "acknowledged", "resolved"]).default("open");
            table.big_integer("resolved_by").nullable();
            table.foreign("resolved_by").references("users", "id").restrict_on_delete();
            table.timestamp("resolved_at").nullable();
        })
        .await?;

    for statement in [
        "ALTER TABLE stock_transactions ADD CONSTRAINT stock_transactions_sign_check CHECK (
            (type = 'sale' AND quantity < 0)
            OR (type IN ('restock', 'return') AND quantity > 0)
            OR (type = 'adjustment' AND quantity <> 0)
        )",
        "CREATE UNIQUE INDEX reorder_alerts_unresolved_unique ON reorder_alerts (product_id)
            WHERE status <> 'resolved'",
        "CREATE FUNCTION reject_ledger_change() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            RAISE EXCEPTION 'stock_transactions is append-only';
        END $$",
        "CREATE TRIGGER stock_transactions_append_only BEFORE UPDATE OR DELETE ON stock_transactions
            FOR EACH ROW EXECUTE FUNCTION reject_ledger_change()",
        "CREATE FUNCTION create_stock_level() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            INSERT INTO stock_levels (product_id, current_quantity, last_updated)
            VALUES (NEW.id, 0, NEW.created_at);
            RETURN NEW;
        END $$",
        "CREATE TRIGGER products_create_stock_level AFTER INSERT ON products
            FOR EACH ROW EXECUTE FUNCTION create_stock_level()",
        "CREATE FUNCTION apply_stock_transaction() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            UPDATE stock_levels
            SET current_quantity = current_quantity + NEW.quantity, last_updated = NEW.created_at
            WHERE product_id = NEW.product_id;
            RETURN NEW;
        END $$",
        "CREATE TRIGGER stock_transactions_apply AFTER INSERT ON stock_transactions
            FOR EACH ROW EXECUTE FUNCTION apply_stock_transaction()",
        // Safety stock is half the demand expected during the lead time...
        "CREATE VIEW product_stock AS
        SELECT p.id AS product_id, p.sku, p.name, c.name AS category_name, s.name AS supplier_name,
            s.lead_time_days, p.reorder_quantity, l.current_quantity,
            COALESCE(v.avg_daily_sales, 0)::numeric(12, 2) AS avg_daily_sales,
            r.suggested AS suggested_reorder_point,
            COALESCE(p.reorder_point_override, r.suggested) AS reorder_point,
            l.current_quantity <= COALESCE(p.reorder_point_override, r.suggested) AS is_low
        FROM products p
        JOIN categories c ON c.id = p.category_id
        JOIN suppliers s ON s.id = p.supplier_id
        JOIN stock_levels l ON l.product_id = p.id
        LEFT JOIN LATERAL (
            SELECT avg_daily_sales FROM sales_velocity
            WHERE product_id = p.id ORDER BY period_end DESC LIMIT 1
        ) v ON TRUE
        CROSS JOIN LATERAL (
            SELECT CEIL(COALESCE(v.avg_daily_sales, 0) * s.lead_time_days * 1.5)::int AS suggested
        ) r",
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
