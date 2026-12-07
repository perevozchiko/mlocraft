use super::*;

impl Workspace {
    /// Exports workspace tasks in CSV format according to RFC 4180.
    pub fn export_csv(&self) -> String {
        fn csv_escape(s: &str) -> String {
            if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
                format!("\"{}\"", s.replace('"', "\"\""))
            } else {
                s.to_string()
            }
        }

        fn walk(ws: &Workspace, id: TaskId, out: &mut String) {
            let task = &ws.tasks[&id];
            if task.deleted_at.is_some() {
                return;
            }
            let kind_str = match task.kind {
                TaskKind::Task => "task",
                TaskKind::Project => "project",
                TaskKind::Folder => "folder",
            };
            let status_str = match task.status {
                TaskStatus::Active => "active",
                TaskStatus::Completed => "completed",
                TaskStatus::Canceled => "canceled",
            };
            let parent_str = task.parent.map_or(String::new(), |p| p.0.to_string());
            let start_str = task.dates.start.map_or(String::new(), |d| d.to_string());
            let due_str = task.dates.due.map_or(String::new(), |d| d.to_string());
            let completed_str = task
                .dates
                .completed
                .map_or(String::new(), |d| d.to_string());
            let context_names: Vec<_> = task
                .contexts
                .iter()
                .filter_map(|cid| ws.contexts.get(cid).map(|c| c.name.as_str()))
                .collect();
            let contexts_str = context_names.join(";");

            out.push_str(&format!(
                "{},{},{},{},{},{},{},{},{},{}\n",
                task.id.0,
                parent_str,
                kind_str,
                status_str,
                csv_escape(&task.title),
                csv_escape(&task.notes),
                start_str,
                due_str,
                completed_str,
                csv_escape(&contexts_str),
            ));
            for child in &task.children {
                walk(ws, *child, out);
            }
        }

        let mut out =
            String::from("id,parent_id,kind,status,title,notes,start,due,completed,contexts\n");
        for root in &self.roots {
            walk(self, *root, &mut out);
        }
        out
    }

    /// Collects items for reporting with hierarchy depth based on ReportOptions.
    pub fn collect_report_items<'a>(&'a self, options: &ReportOptions) -> Vec<ReportItem<'a>> {
        let mut items = Vec::new();
        match &options.scope {
            ReportScope::FullWorkspace => {
                if options.show_hierarchy {
                    fn walk<'a>(
                        ws: &'a Workspace,
                        id: TaskId,
                        depth: usize,
                        items: &mut Vec<ReportItem<'a>>,
                    ) {
                        if let Some(task) = ws.tasks.get(&id) {
                            if task.deleted_at.is_some() {
                                return;
                            }
                            items.push(ReportItem { task, depth });
                            for cid in &task.children {
                                walk(ws, *cid, depth + 1, items);
                            }
                        }
                    }
                    for root in &self.roots {
                        walk(self, *root, 0, &mut items);
                    }
                } else {
                    fn walk_flat<'a>(
                        ws: &'a Workspace,
                        id: TaskId,
                        items: &mut Vec<ReportItem<'a>>,
                    ) {
                        if let Some(task) = ws.tasks.get(&id) {
                            if task.deleted_at.is_some() {
                                return;
                            }
                            items.push(ReportItem { task, depth: 0 });
                            for cid in &task.children {
                                walk_flat(ws, *cid, items);
                            }
                        }
                    }
                    for root in &self.roots {
                        walk_flat(self, *root, &mut items);
                    }
                }
            }
            ReportScope::Branch(root_id) => {
                if options.show_hierarchy {
                    fn walk_branch<'a>(
                        ws: &'a Workspace,
                        id: TaskId,
                        depth: usize,
                        items: &mut Vec<ReportItem<'a>>,
                    ) {
                        if let Some(task) = ws.tasks.get(&id) {
                            if task.deleted_at.is_some() {
                                return;
                            }
                            items.push(ReportItem { task, depth });
                            for cid in &task.children {
                                walk_branch(ws, *cid, depth + 1, items);
                            }
                        }
                    }
                    walk_branch(self, *root_id, 0, &mut items);
                } else {
                    fn walk_branch_flat<'a>(
                        ws: &'a Workspace,
                        id: TaskId,
                        items: &mut Vec<ReportItem<'a>>,
                    ) {
                        if let Some(task) = ws.tasks.get(&id) {
                            if task.deleted_at.is_some() {
                                return;
                            }
                            items.push(ReportItem { task, depth: 0 });
                            for cid in &task.children {
                                walk_branch_flat(ws, *cid, items);
                            }
                        }
                    }
                    walk_branch_flat(self, *root_id, &mut items);
                }
            }
            ReportScope::ExplicitTasks(ids) => {
                let id_set: BTreeSet<TaskId> = ids.iter().copied().collect();
                for id in ids {
                    if let Some(task) = self.tasks.get(id) {
                        if task.deleted_at.is_some() {
                            continue;
                        }
                        let depth = if options.show_hierarchy {
                            let mut d = 0;
                            let mut cur = task.parent;
                            while let Some(pid) = cur {
                                if id_set.contains(&pid) {
                                    d += 1;
                                }
                                cur = self.tasks.get(&pid).and_then(|p| p.parent);
                            }
                            d
                        } else {
                            0
                        };
                        items.push(ReportItem { task, depth });
                    }
                }
            }
        }
        items
    }

    /// Generates a complete standalone HTML report with print-ready stylesheet.
    pub fn export_html_report(&self, options: &ReportOptions) -> String {
        fn html_escape(s: &str) -> String {
            let mut out = String::with_capacity(s.len());
            for c in s.chars() {
                match c {
                    '&' => out.push_str("&amp;"),
                    '<' => out.push_str("&lt;"),
                    '>' => out.push_str("&gt;"),
                    '"' => out.push_str("&quot;"),
                    '\'' => out.push_str("&#39;"),
                    _ => out.push(c),
                }
            }
            out
        }

        let items = self.collect_report_items(options);
        let today = chrono::Local::now().date_naive();
        let total = items.len();
        let completed = items
            .iter()
            .filter(|i| i.task.status == TaskStatus::Completed)
            .count();
        let active = items
            .iter()
            .filter(|i| i.task.status == TaskStatus::Active)
            .count();
        let overdue = items
            .iter()
            .filter(|i| {
                i.task.status == TaskStatus::Active
                    && i.task.dates.due.is_some_and(|due| due < today)
            })
            .count();

        let mut out = String::new();
        out.push_str("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n");
        out.push_str("<meta charset=\"UTF-8\">\n");
        out.push_str(
            "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n",
        );
        out.push_str(&format!("<title>{}</title>\n", html_escape(&options.title)));
        out.push_str("<style>\n");
        out.push_str(r#"
  :root {
    --text-color: #1e293b;
    --text-muted: #64748b;
    --border-color: #e2e8f0;
    --bg-surface: #ffffff;
    --bg-page: #f8fafc;
    --font-sans: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
  }
  @media (prefers-color-scheme: dark) {
    :root {
      --text-color: #f1f5f9;
      --text-muted: #94a3b8;
      --border-color: #334155;
      --bg-surface: #1e293b;
      --bg-page: #0f172a;
    }
  }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    font-family: var(--font-sans);
    color: var(--text-color);
    background-color: var(--bg-page);
    line-height: 1.5;
    padding: 24px 16px;
  }
  .report-container {
    max-width: 900px;
    margin: 0 auto;
    background: var(--bg-surface);
    border: 1px solid var(--border-color);
    border-radius: 8px;
    padding: 32px;
    box-shadow: 0 4px 6px -1px rgba(0,0,0,0.05);
  }
  .report-header {
    border-bottom: 2px solid var(--border-color);
    padding-bottom: 20px;
    margin-bottom: 24px;
  }
  .report-title-row {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 16px;
  }
  h1 { font-size: 24px; font-weight: 700; color: var(--text-color); margin-bottom: 6px; }
  .report-meta { font-size: 13px; color: var(--text-muted); }
  .report-stats {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin-top: 14px;
  }
  .stat-pill {
    font-size: 12px;
    font-weight: 600;
    padding: 4px 10px;
    border-radius: 9999px;
    background: #f1f5f9;
    color: #475569;
    border: 1px solid var(--border-color);
  }
  .stat-pill.completed { background: #dcfce7; color: #166534; border-color: #bbf7d0; }
  .stat-pill.active { background: #e0f2fe; color: #0369a1; border-color: #bae6fd; }
  .stat-pill.overdue { background: #fee2e2; color: #991b1b; border-color: #fecaca; }
  .no-print { margin-bottom: 8px; }
  .btn-print {
    background: #2563eb;
    color: #ffffff;
    border: none;
    border-radius: 6px;
    padding: 8px 16px;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
  }
  .btn-print:hover { background: #1d4ed8; }
  .task-list { display: flex; flex-direction: column; gap: 6px; }
  .task-row {
    border-bottom: 1px solid var(--border-color);
    padding: 8px 0;
    page-break-inside: avoid;
    break-inside: avoid;
  }
  .task-row:last-child { border-bottom: none; }
  .task-main { display: flex; align-items: flex-start; gap: 10px; }
  .task-status-icon {
    font-size: 15px;
    line-height: 1.4;
    user-select: none;
  }
  .status-completed { color: #16a34a; font-weight: bold; }
  .status-active { color: #94a3b8; }
  .status-canceled { color: #dc2626; }
  .task-content { flex: 1; min-width: 0; }
  .task-title-line { display: flex; flex-wrap: wrap; align-items: baseline; gap: 8px; }
  .task-title { font-size: 14px; font-weight: 500; word-break: break-word; }
  .task-title.is-completed { text-decoration: line-through; color: var(--text-muted); }
  .task-kind-tag {
    font-size: 10px;
    font-weight: 700;
    text-transform: uppercase;
    padding: 1px 6px;
    border-radius: 4px;
    background: #e2e8f0;
    color: #475569;
  }
  .badges-wrap { display: inline-flex; flex-wrap: wrap; gap: 6px; margin-top: 4px; }
  .badge {
    font-size: 11px;
    padding: 2px 7px;
    border-radius: 4px;
    font-weight: 500;
    white-space: nowrap;
  }
  .badge-flag { color: #ffffff; }
  .badge-context { background: #e0f2fe; color: #0284c7; }
  .badge-date { background: #f1f5f9; color: #475569; }
  .badge-overdue { background: #fee2e2; color: #dc2626; font-weight: 600; }
  .badge-done { background: #dcfce7; color: #16a34a; }
  .badge-effort { background: #fef3c7; color: #d97706; }
  .badge-priority { background: #f3e8ff; color: #7e22ce; }
  .task-notes {
    margin-top: 6px;
    padding: 6px 12px;
    background: #f8fafc;
    border-left: 3px solid #cbd5e1;
    font-size: 12px;
    color: var(--text-muted);
    white-space: pre-wrap;
    word-break: break-word;
    border-radius: 0 4px 4px 0;
  }
  @media print {
    @page { margin: 12mm 15mm; size: auto; }
    body { background: #fff !important; color: #000 !important; padding: 0 !important; font-size: 10pt; }
    .report-container { max-width: 100% !important; border: none !important; box-shadow: none !important; padding: 0 !important; }
    .no-print { display: none !important; }
    .task-row { page-break-inside: avoid; break-inside: avoid; border-bottom: 1px solid #ddd; }
    .task-notes { background: #fafafa !important; border-left: 2px solid #888 !important; color: #333 !important; }
    .badge { border: 1px solid #bbb !important; }
    .stat-pill { border: 1px solid #999 !important; }
  }
"#);
        out.push_str("</style>\n</head>\n<body>\n");
        out.push_str("<div class=\"report-container\">\n");
        out.push_str("  <header class=\"report-header\">\n");
        out.push_str("    <div class=\"report-title-row\">\n");
        out.push_str("      <div>\n");
        out.push_str(&format!(
            "        <h1>{}</h1>\n",
            html_escape(&options.title)
        ));
        out.push_str(&format!(
            "        <div class=\"report-meta\">Generated on {} UTC</div>\n",
            chrono::Utc::now().format("%Y-%m-%d %H:%M")
        ));
        out.push_str("      </div>\n");
        out.push_str("      <div class=\"no-print\">\n");
        out.push_str("        <button onclick=\"window.print()\" class=\"btn-print\">🖨️ Print / Save as PDF</button>\n");
        out.push_str("      </div>\n");
        out.push_str("    </div>\n");
        out.push_str("    <div class=\"report-stats\">\n");
        out.push_str(&format!(
            "      <span class=\"stat-pill\">Total: {}</span>\n",
            total
        ));
        out.push_str(&format!(
            "      <span class=\"stat-pill active\">Active: {}</span>\n",
            active
        ));
        out.push_str(&format!(
            "      <span class=\"stat-pill completed\">Completed: {}</span>\n",
            completed
        ));
        if overdue > 0 {
            out.push_str(&format!(
                "      <span class=\"stat-pill overdue\">Overdue: {}</span>\n",
                overdue
            ));
        }
        out.push_str("    </div>\n");
        out.push_str("  </header>\n\n");

        out.push_str("  <main class=\"task-list\">\n");
        for item in &items {
            let task = item.task;
            let indent_px = item.depth * 24;
            let (status_class, status_symbol) = match task.status {
                TaskStatus::Completed => ("status-completed", "☑"),
                TaskStatus::Canceled => ("status-canceled", "☒"),
                TaskStatus::Active => ("status-active", "☐"),
            };
            let is_completed_class = if task.status == TaskStatus::Completed {
                " is-completed"
            } else {
                ""
            };

            out.push_str(&format!(
                "    <div class=\"task-row\" style=\"margin-left: {}px;\">\n",
                indent_px
            ));
            out.push_str("      <div class=\"task-main\">\n");
            if options.include_status {
                out.push_str(&format!(
                    "        <span class=\"task-status-icon {}\">{}</span>\n",
                    status_class, status_symbol
                ));
            }
            out.push_str("        <div class=\"task-content\">\n");
            out.push_str("          <div class=\"task-title-line\">\n");

            match task.kind {
                TaskKind::Project => {
                    out.push_str("            <span class=\"task-kind-tag\">Project</span>\n");
                }
                TaskKind::Folder => {
                    out.push_str("            <span class=\"task-kind-tag\">Folder</span>\n");
                }
                TaskKind::Task => {}
            }

            out.push_str(&format!(
                "            <span class=\"task-title{}\">{}</span>\n",
                is_completed_class,
                html_escape(&task.title)
            ));
            out.push_str("          </div>\n");

            let mut badges = Vec::new();

            if options.include_flags {
                if let Some(fid) = task.flag {
                    if let Some(flag) = self.flags.get(&fid) {
                        badges.push(format!(
                            "<span class=\"badge badge-flag\" style=\"background-color: {};\">⚑ {}</span>",
                            flag.color.hex(),
                            html_escape(&flag.name)
                        ));
                    }
                }
            }

            if options.include_contexts {
                for cid in &task.contexts {
                    if let Some(ctx) = self.contexts.get(cid) {
                        badges.push(format!(
                            "<span class=\"badge badge-context\">@{}</span>",
                            html_escape(&ctx.name)
                        ));
                    }
                }
            }

            if options.include_dates {
                if let Some(due) = task.dates.due {
                    if task.status == TaskStatus::Active && due < today {
                        badges.push(format!(
                            "<span class=\"badge badge-overdue\">Due: {} (OVERDUE)</span>",
                            due
                        ));
                    } else {
                        badges.push(format!(
                            "<span class=\"badge badge-date\">Due: {}</span>",
                            due
                        ));
                    }
                }
                if let Some(start) = task.dates.start {
                    badges.push(format!(
                        "<span class=\"badge badge-date\">Start: {}</span>",
                        start
                    ));
                }
                if let Some(done) = task.dates.completed {
                    badges.push(format!(
                        "<span class=\"badge badge-done\">Done: {}</span>",
                        done
                    ));
                }
            }

            if options.include_effort {
                if let Some(effort) = task.effort_points {
                    badges.push(format!(
                        "<span class=\"badge badge-effort\">Effort: {}</span>",
                        effort
                    ));
                }
            }

            if options.include_priority {
                if let Some((score, _)) = self.rank_task_breakdown(task.id, today) {
                    badges.push(format!(
                        "<span class=\"badge badge-priority\">Score: {}</span>",
                        score
                    ));
                }
            }

            if !badges.is_empty() {
                out.push_str("          <div class=\"badges-wrap\">\n");
                for b in badges {
                    out.push_str(&format!("            {}\n", b));
                }
                out.push_str("          </div>\n");
            }

            if options.include_notes && !options.hide_private && !task.notes.trim().is_empty() {
                out.push_str(&format!(
                    "          <div class=\"task-notes\">{}</div>\n",
                    html_escape(task.notes.trim())
                ));
            }

            out.push_str("        </div>\n");
            out.push_str("      </div>\n");
            out.push_str("    </div>\n");
        }
        out.push_str("  </main>\n");
        out.push_str("</div>\n");
        out.push_str("</body>\n</html>\n");

        out
    }

    /// Generates a GitHub-flavored Markdown report.
    pub fn export_markdown_report(&self, options: &ReportOptions) -> String {
        let items = self.collect_report_items(options);
        let today = chrono::Local::now().date_naive();
        let total = items.len();
        let completed = items
            .iter()
            .filter(|i| i.task.status == TaskStatus::Completed)
            .count();
        let active = items
            .iter()
            .filter(|i| i.task.status == TaskStatus::Active)
            .count();
        let overdue = items
            .iter()
            .filter(|i| {
                i.task.status == TaskStatus::Active
                    && i.task.dates.due.is_some_and(|due| due < today)
            })
            .count();

        let mut out = String::new();
        out.push_str(&format!("# {}\n\n", options.title));
        out.push_str(&format!(
            "*Generated: {} UTC • {} tasks ({} completed, {} active, {} overdue)*\n\n",
            chrono::Utc::now().format("%Y-%m-%d %H:%M"),
            total,
            completed,
            active,
            overdue
        ));

        for item in &items {
            let indent = "  ".repeat(item.depth);
            let status_mark = match item.task.status {
                TaskStatus::Completed => "x",
                TaskStatus::Canceled => "-",
                TaskStatus::Active => " ",
            };
            let kind_prefix = match item.task.kind {
                TaskKind::Project => "[Project] ",
                TaskKind::Folder => "[Folder] ",
                TaskKind::Task => "",
            };

            let mut meta_parts = Vec::new();
            if options.include_flags {
                if let Some(fid) = item.task.flag {
                    if let Some(flag) = self.flags.get(&fid) {
                        meta_parts.push(format!("⚑ {}", flag.name));
                    }
                }
            }
            if options.include_contexts {
                for cid in &item.task.contexts {
                    if let Some(ctx) = self.contexts.get(cid) {
                        meta_parts.push(format!("@{}", ctx.name));
                    }
                }
            }
            if options.include_dates {
                if let Some(due) = item.task.dates.due {
                    if item.task.status == TaskStatus::Active && due < today {
                        meta_parts.push(format!("(Due: {} OVERDUE)", due));
                    } else {
                        meta_parts.push(format!("(Due: {})", due));
                    }
                }
                if let Some(start) = item.task.dates.start {
                    meta_parts.push(format!("(Start: {})", start));
                }
                if let Some(done) = item.task.dates.completed {
                    meta_parts.push(format!("(Done: {})", done));
                }
            }
            if options.include_effort {
                if let Some(effort) = item.task.effort_points {
                    meta_parts.push(format!("[Effort: {}]", effort));
                }
            }
            if options.include_priority {
                if let Some((score, _)) = self.rank_task_breakdown(item.task.id, today) {
                    meta_parts.push(format!("[Score: {}]", score));
                }
            }

            let meta_str = if meta_parts.is_empty() {
                String::new()
            } else {
                format!(" {}", meta_parts.join(" "))
            };

            let status_str = if options.include_status {
                format!("- [{}] ", status_mark)
            } else {
                "- ".to_string()
            };

            out.push_str(&format!(
                "{}{}{}{}{}\n",
                indent, status_str, kind_prefix, item.task.title, meta_str
            ));

            if options.include_notes && !options.hide_private && !item.task.notes.trim().is_empty()
            {
                for line in item.task.notes.trim().lines() {
                    out.push_str(&format!("{}  > {}\n", indent, line));
                }
            }
        }
        out
    }

    /// Generates a clean plain-text outline report.
    pub fn export_text_report(&self, options: &ReportOptions) -> String {
        let items = self.collect_report_items(options);
        let today = chrono::Local::now().date_naive();
        let total = items.len();
        let completed = items
            .iter()
            .filter(|i| i.task.status == TaskStatus::Completed)
            .count();
        let active = items
            .iter()
            .filter(|i| i.task.status == TaskStatus::Active)
            .count();
        let overdue = items
            .iter()
            .filter(|i| {
                i.task.status == TaskStatus::Active
                    && i.task.dates.due.is_some_and(|due| due < today)
            })
            .count();

        let mut out = String::new();
        out.push_str(
            "================================================================================\n",
        );
        out.push_str(&format!("{}\n", options.title));
        out.push_str(&format!(
            "Generated: {} UTC\nTotal tasks: {} | Completed: {} | Active: {} | Overdue: {}\n",
            chrono::Utc::now().format("%Y-%m-%d %H:%M"),
            total,
            completed,
            active,
            overdue
        ));
        out.push_str(
            "================================================================================\n\n",
        );

        for item in &items {
            let indent = "    ".repeat(item.depth);
            let status_mark = match item.task.status {
                TaskStatus::Completed => "[X]",
                TaskStatus::Canceled => "[-]",
                TaskStatus::Active => "[ ]",
            };
            let kind_prefix = match item.task.kind {
                TaskKind::Project => "[Project] ",
                TaskKind::Folder => "[Folder] ",
                TaskKind::Task => "",
            };

            let mut meta_parts = Vec::new();
            if options.include_flags {
                if let Some(fid) = item.task.flag {
                    if let Some(flag) = self.flags.get(&fid) {
                        meta_parts.push(format!("⚑ {}", flag.name));
                    }
                }
            }
            if options.include_contexts {
                for cid in &item.task.contexts {
                    if let Some(ctx) = self.contexts.get(cid) {
                        meta_parts.push(format!("@{}", ctx.name));
                    }
                }
            }
            if options.include_dates {
                if let Some(due) = item.task.dates.due {
                    if item.task.status == TaskStatus::Active && due < today {
                        meta_parts.push(format!("(Due: {} OVERDUE)", due));
                    } else {
                        meta_parts.push(format!("(Due: {})", due));
                    }
                }
                if let Some(start) = item.task.dates.start {
                    meta_parts.push(format!("(Start: {})", start));
                }
                if let Some(done) = item.task.dates.completed {
                    meta_parts.push(format!("(Done: {})", done));
                }
            }
            if options.include_effort {
                if let Some(effort) = item.task.effort_points {
                    meta_parts.push(format!("[Effort: {}]", effort));
                }
            }
            if options.include_priority {
                if let Some((score, _)) = self.rank_task_breakdown(item.task.id, today) {
                    meta_parts.push(format!("[Score: {}]", score));
                }
            }

            let meta_str = if meta_parts.is_empty() {
                String::new()
            } else {
                format!(" {}", meta_parts.join(" "))
            };

            let status_str = if options.include_status {
                format!("{} ", status_mark)
            } else {
                "".to_string()
            };

            out.push_str(&format!(
                "{}{}{}{}{}\n",
                indent, status_str, kind_prefix, item.task.title, meta_str
            ));

            if options.include_notes && !options.hide_private && !item.task.notes.trim().is_empty()
            {
                for line in item.task.notes.trim().lines() {
                    out.push_str(&format!("{}    | {}\n", indent, line));
                }
            }
        }
        out
    }

    /// Generates a formatted report in the format requested by `options.format`.
    pub fn generate_report(&self, options: &ReportOptions) -> String {
        match options.format {
            ReportFormat::Html => self.export_html_report(options),
            ReportFormat::Markdown => self.export_markdown_report(options),
            ReportFormat::Text => self.export_text_report(options),
        }
    }
}
