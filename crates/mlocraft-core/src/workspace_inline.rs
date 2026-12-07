use super::*;

impl Workspace {
    /// Pure token parser that does not mutate the workspace.
    pub fn parse_inline_task_tokens_detailed(
        &self,
        raw_line: &str,
        now: Option<NaiveDateTime>,
    ) -> Result<ParsedInlineTask, CoreError> {
        let reference_now = now.unwrap_or_else(|| chrono::Local::now().naive_local());
        let reference_date = reference_now.date();

        let mut tokens: Vec<(String, bool)> = Vec::new();
        let mut word = String::new();
        let mut quoted = false;
        for ch in raw_line.chars() {
            if ch == '"' {
                if !word.is_empty() {
                    tokens.push((std::mem::take(&mut word), quoted));
                }
                quoted = !quoted;
            } else if ch.is_whitespace() && !quoted {
                if !word.is_empty() {
                    tokens.push((std::mem::take(&mut word), false));
                }
            } else {
                word.push(ch);
            }
        }
        if quoted {
            return Err(CoreError::CorruptData("unfinished quoted title".into()));
        }
        if !word.is_empty() {
            tokens.push((word, quoted));
        }

        let mut title_words = Vec::new();
        let mut explicit_kind = None;
        let mut context_names = Vec::new();
        let mut start_date = None;
        let mut due_date = None;
        let mut starred = false;
        let mut imp = 0_u8;
        let mut urg = 0_u8;
        let mut reminder_at = None;
        let mut hide_in_actions = false;

        let mut i = 0;
        while i < tokens.len() {
            let (token, literal) = &tokens[i];
            if *literal {
                title_words.push(token.clone());
                i += 1;
                continue;
            }

            // Options: -star, !star, *
            if token == "!star" || token == "-star" || token == "*" {
                starred = true;
                i += 1;
                continue;
            }

            // Options: -p, -f, -h
            if token == "-p" {
                explicit_kind = Some(TaskKind::Project);
                i += 1;
                continue;
            }
            if token == "-f" {
                explicit_kind = Some(TaskKind::Folder);
                i += 1;
                continue;
            }
            if token == "-h" {
                hide_in_actions = true;
                i += 1;
                continue;
            }

            // Priorities: -i1..-i5, -u1..-u5, imp:N, urg:N
            if let Some(digit_str) = token.strip_prefix("-i") {
                if let Ok(v) = digit_str.parse::<u8>() {
                    if (1..=5).contains(&v) {
                        imp = v * 20;
                        i += 1;
                        continue;
                    }
                }
            }
            if let Some(digit_str) = token.strip_prefix("-u") {
                if let Ok(v) = digit_str.parse::<u8>() {
                    if (1..=5).contains(&v) {
                        urg = v * 20;
                        i += 1;
                        continue;
                    }
                }
            }
            if let Some(imp_str) = token.strip_prefix("imp:") {
                if let Ok(v) = imp_str.parse::<u8>() {
                    if v <= 100 {
                        imp = v;
                        i += 1;
                        continue;
                    }
                }
            }
            if let Some(urg_str) = token.strip_prefix("urg:") {
                if let Ok(v) = urg_str.parse::<u8>() {
                    if v <= 100 {
                        urg = v;
                        i += 1;
                        continue;
                    }
                }
            }

            // Dates: due:YYYY-MM-DD, start:YYYY-MM-DD
            if let Some(d_str) = token.strip_prefix("due:") {
                if let Ok(d) = NaiveDate::parse_from_str(d_str, "%Y-%m-%d") {
                    due_date = Some(d);
                    i += 1;
                    continue;
                }
            }
            if let Some(s_str) = token.strip_prefix("start:") {
                if let Ok(s) = NaiveDate::parse_from_str(s_str, "%Y-%m-%d") {
                    start_date = Some(s);
                    i += 1;
                    continue;
                }
            }
            if token == "-s" && i + 1 < tokens.len() && !tokens[i + 1].1 {
                if let Ok(s) = NaiveDate::parse_from_str(&tokens[i + 1].0, "%Y-%m-%d") {
                    start_date = Some(s);
                    i += 2;
                    continue;
                }
            }

            // Context: @context_name
            if let Some(ctx_name) = token.strip_prefix('@') {
                let clean = ctx_name.trim_matches(|c: char| c == ',' || c == ';');
                if !clean.is_empty() {
                    context_names.push(clean.to_owned());
                    i += 1;
                    continue;
                }
            }
            // Context keyword: context @calls or context calls
            let lower_token = token.to_lowercase();
            if (lower_token == "context" || lower_token == "контекст")
                && i + 1 < tokens.len()
                && !tokens[i + 1].1
            {
                let clean = tokens[i + 1]
                    .0
                    .trim_matches(|c: char| c == '@' || c == ',' || c == ';');
                if !clean.is_empty() {
                    context_names.push(clean.to_owned());
                    i += 2;
                    continue;
                }
            }

            // Remind keyword phrases
            if is_remind_token(token) {
                let j = i + 1;
                if let Some((duration, consumed)) = parse_duration_tokens(&tokens, j) {
                    let mut total_consumed = 1 + consumed;
                    match duration {
                        DurationSpec::Minutes(m) => {
                            reminder_at = Some(reference_now + Duration::minutes(m));
                        }
                        DurationSpec::Hours(h) => {
                            reminder_at = Some(reference_now + Duration::hours(h));
                        }
                        DurationSpec::Days(d) => {
                            let target = reference_date + Duration::days(d);
                            if let Some((time, time_consumed)) =
                                parse_time_tokens(&tokens, j + consumed)
                            {
                                reminder_at = Some(NaiveDateTime::new(target, time));
                                total_consumed += time_consumed;
                            } else {
                                reminder_at = Some(NaiveDateTime::new(
                                    target,
                                    NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
                                ));
                            }
                            if due_date.is_none() {
                                due_date = Some(target);
                            }
                        }
                        DurationSpec::Weeks(w) => {
                            let target = reference_date + Duration::weeks(w);
                            if let Some((time, time_consumed)) =
                                parse_time_tokens(&tokens, j + consumed)
                            {
                                reminder_at = Some(NaiveDateTime::new(target, time));
                                total_consumed += time_consumed;
                            } else {
                                reminder_at = Some(NaiveDateTime::new(
                                    target,
                                    NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
                                ));
                            }
                            if due_date.is_none() {
                                due_date = Some(target);
                            }
                        }
                    }
                    i += total_consumed;
                    continue;
                }

                // Check "remind tomorrow [time]"
                if j < tokens.len() && !tokens[j].1 {
                    let next_low = tokens[j].0.to_lowercase();
                    if next_low == "tomorrow" || next_low == "завтра" {
                        let target = reference_date + Duration::days(1);
                        let mut total = 2;
                        if let Some((time, time_consumed)) = parse_time_tokens(&tokens, j + 1) {
                            reminder_at = Some(NaiveDateTime::new(target, time));
                            total += time_consumed;
                        } else {
                            reminder_at = Some(NaiveDateTime::new(
                                target,
                                NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
                            ));
                        }
                        if due_date.is_none() {
                            due_date = Some(target);
                        }
                        i += total;
                        continue;
                    }
                    // Check "remind <weekday> [time]"
                    if let Some(wd) = parse_weekday_token(&tokens[j].0) {
                        let target = next_weekday_date(reference_date, wd);
                        let mut total = 2;
                        if let Some((time, time_consumed)) = parse_time_tokens(&tokens, j + 1) {
                            reminder_at = Some(NaiveDateTime::new(target, time));
                            total += time_consumed;
                        } else {
                            reminder_at = Some(NaiveDateTime::new(
                                target,
                                NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
                            ));
                        }
                        if due_date.is_none() {
                            due_date = Some(target);
                        }
                        i += total;
                        continue;
                    }
                    // Check "remind [time]"
                    if let Some((time, time_consumed)) = parse_time_tokens(&tokens, j) {
                        let target = if time > reference_now.time() {
                            reference_date
                        } else {
                            reference_date + Duration::days(1)
                        };
                        reminder_at = Some(NaiveDateTime::new(target, time));
                        i += 1 + time_consumed;
                        continue;
                    }
                }

                // Standalone remind
                let target_date = due_date.unwrap_or_else(|| reference_date + Duration::days(1));
                reminder_at = Some(NaiveDateTime::new(
                    target_date,
                    NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
                ));
                i += 1;
                continue;
            }

            // Standalone duration: in 2 d / in 3 days / через 2 д
            if let Some((duration, consumed)) = parse_duration_tokens(&tokens, i) {
                match duration {
                    DurationSpec::Days(d) => {
                        let target = reference_date + Duration::days(d);
                        due_date = Some(target);
                    }
                    DurationSpec::Weeks(w) => {
                        let target = reference_date + Duration::weeks(w);
                        due_date = Some(target);
                    }
                    DurationSpec::Minutes(m) => {
                        reminder_at = Some(reference_now + Duration::minutes(m));
                    }
                    DurationSpec::Hours(h) => {
                        reminder_at = Some(reference_now + Duration::hours(h));
                    }
                }
                i += consumed;
                continue;
            }

            // Standalone tomorrow / завтра
            if lower_token == "tomorrow" || lower_token == "завтра" {
                let target = reference_date + Duration::days(1);
                due_date = Some(target);
                let mut total = 1;
                if let Some((time, time_consumed)) = parse_time_tokens(&tokens, i + 1) {
                    reminder_at = Some(NaiveDateTime::new(target, time));
                    total += time_consumed;
                }
                i += total;
                continue;
            }

            // Standalone today / сегодня
            if lower_token == "today" || lower_token == "сегодня" {
                let target = reference_date;
                due_date = Some(target);
                let mut total = 1;
                if let Some((time, time_consumed)) = parse_time_tokens(&tokens, i + 1) {
                    reminder_at = Some(NaiveDateTime::new(target, time));
                    total += time_consumed;
                }
                i += total;
                continue;
            }

            // Standalone weekday: e.g. Friday 2pm
            if let Some(wd) = parse_weekday_token(token) {
                let target = next_weekday_date(reference_date, wd);
                due_date = Some(target);
                let mut total = 1;
                if let Some((time, time_consumed)) = parse_time_tokens(&tokens, i + 1) {
                    reminder_at = Some(NaiveDateTime::new(target, time));
                    total += time_consumed;
                }
                i += total;
                continue;
            }

            // Regular word
            title_words.push(token.clone());
            i += 1;
        }

        let title = title_words.join(" ");
        if title.trim().is_empty() {
            return Err(CoreError::CorruptData("task title is empty".into()));
        }

        let mut contexts = BTreeSet::new();
        for name in &context_names {
            if let Some(c) = self
                .contexts
                .values()
                .find(|c| c.name.eq_ignore_ascii_case(name))
            {
                contexts.insert(c.id);
            }
        }

        Ok(ParsedInlineTask {
            title,
            kind: explicit_kind,
            contexts,
            context_names,
            start_date,
            due_date,
            starred,
            importance: imp,
            urgency: urg,
            reminder_at,
            hide_in_actions,
        })
    }

    #[allow(clippy::type_complexity)]
    pub fn parse_inline_task_tokens(
        &mut self,
        raw_line: &str,
    ) -> Result<
        (
            String,
            Option<TaskKind>,
            BTreeSet<ContextId>,
            Option<NaiveDate>,
            Option<NaiveDate>,
            bool,
            u8,
            u8,
        ),
        CoreError,
    > {
        let parsed = self.parse_inline_task_tokens_detailed(raw_line, None)?;
        let mut contexts = parsed.contexts;
        for name in &parsed.context_names {
            if !self
                .contexts
                .values()
                .any(|c| c.name.eq_ignore_ascii_case(name))
            {
                let cid = self.create_context(name)?;
                contexts.insert(cid);
            }
        }
        Ok((
            parsed.title,
            parsed.kind,
            contexts,
            parsed.start_date,
            parsed.due_date,
            parsed.starred,
            parsed.importance,
            parsed.urgency,
        ))
    }
}
