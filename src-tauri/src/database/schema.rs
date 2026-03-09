pub const CREATE_TASKS: &str = "
CREATE TABLE IF NOT EXISTS tasks (
    task_id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL,
    title TEXT NOT NULL,
    objective TEXT,
    selected_policy TEXT NOT NULL,
    provider_binding TEXT,
    status TEXT NOT NULL DEFAULT 'draft',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
";

pub const CREATE_STEPS: &str = "
CREATE TABLE IF NOT EXISTS steps (
    step_id TEXT PRIMARY KEY,
    task_id TEXT NOT NULL,
    type TEXT NOT NULL,
    provider TEXT,
    status TEXT NOT NULL DEFAULT 'pending',
    order_index INTEGER NOT NULL,
    started_at TEXT,
    ended_at TEXT,
    inputs TEXT,
    outputs TEXT,
    logs TEXT,
    risk_flags TEXT,
    FOREIGN KEY (task_id) REFERENCES tasks(task_id)
);
";

pub const CREATE_POLICIES: &str = "
CREATE TABLE IF NOT EXISTS policies (
    policy_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    steps_template TEXT NOT NULL,
    default_provider TEXT,
    risk_rules TEXT
);
";

pub const CREATE_PROVIDERS: &str = "
CREATE TABLE IF NOT EXISTS providers (
    provider_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    cli_command TEXT NOT NULL,
    supports_plan BOOLEAN DEFAULT 0,
    supports_patch BOOLEAN DEFAULT 1,
    supports_review BOOLEAN DEFAULT 0,
    supports_long_run BOOLEAN DEFAULT 1,
    status TEXT DEFAULT 'available'
);
";

pub const CREATE_PROJECTS: &str = "
CREATE TABLE IF NOT EXISTS projects (
    project_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    path TEXT NOT NULL,
    last_opened_at TEXT NOT NULL
);
";

pub const CREATE_APPROVAL_RECORDS: &str = "
CREATE TABLE IF NOT EXISTS approval_records (
    approval_id TEXT PRIMARY KEY,
    step_id TEXT NOT NULL,
    trigger TEXT NOT NULL,
    action TEXT NOT NULL,
    comment TEXT,
    created_at TEXT NOT NULL,
    FOREIGN KEY (step_id) REFERENCES steps(step_id)
);
";

pub const ALL_TABLES: &[&str] = &[
    CREATE_TASKS,
    CREATE_STEPS,
    CREATE_POLICIES,
    CREATE_PROVIDERS,
    CREATE_PROJECTS,
    CREATE_APPROVAL_RECORDS,
];
