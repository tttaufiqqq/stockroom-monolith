export interface Product {
    id: number;
    sku: string;
    name: string;
    category_id: number;
    supplier_id: number;
    unit_cost: string;
    unit_price: string;
    reorder_point_override: number | null;
    reorder_quantity: number;
}

export interface ProductStock {
    product_id: number;
    sku: string;
    name: string;
    category_name: string;
    supplier_name: string;
    lead_time_days: number;
    reorder_quantity: number;
    current_quantity: number;
    avg_daily_sales: string;
    suggested_reorder_point: number;
    reorder_point: number;
    is_low: boolean;
}

export type TransactionType = 'sale' | 'restock' | 'adjustment' | 'return';

export interface StockTransaction {
    id: number;
    kind: TransactionType;
    quantity: number;
    reference_note: string | null;
    created_at: string;
    author: { name: string };
}

export type AlertStatus = 'open' | 'acknowledged' | 'resolved';

export interface ReorderAlert {
    id: number;
    product_id: number;
    triggered_at: string;
    suggested_quantity: number;
    status: AlertStatus;
    resolved_at: string | null;
    product: Product;
    resolver: { name: string } | null;
}

export interface Supplier {
    id: number;
    name: string;
    contact_email: string;
    contact_phone: string;
    lead_time_days: number;
}

export interface Category {
    id: number;
    name: string;
}

export interface Shared {
    name: string;
    auth: {
        user: { name: string; role: 'admin' | 'staff' } | null;
        can: { manageCatalog: boolean; adjustStock: boolean; resolveAlerts: boolean };
    };
    openAlerts: number;
    [key: string]: unknown;
}
