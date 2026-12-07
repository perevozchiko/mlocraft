use super::*;

impl Workspace {
    pub fn create_saved_view(
        &mut self,
        name: impl Into<String>,
        filter: ViewFilter,
    ) -> Result<ViewId, CoreError> {
        self.create_saved_view_full(name, filter, None, 0, None)
    }

    pub fn create_saved_view_with_uuid(
        &mut self,
        uuid: Uuid,
        name: impl Into<String>,
        filter: ViewFilter,
    ) -> Result<ViewId, CoreError> {
        self.create_saved_view_with_uuid_full(uuid, name, filter, None, 0, None)
    }

    pub fn create_saved_view_full(
        &mut self,
        name: impl Into<String>,
        filter: ViewFilter,
        group: Option<String>,
        order: i32,
        hotkey: Option<String>,
    ) -> Result<ViewId, CoreError> {
        self.create_saved_view_with_uuid_full(Uuid::new_v4(), name, filter, group, order, hotkey)
    }

    pub fn create_saved_view_with_uuid_full(
        &mut self,
        uuid: Uuid,
        name: impl Into<String>,
        filter: ViewFilter,
        group: Option<String>,
        order: i32,
        hotkey: Option<String>,
    ) -> Result<ViewId, CoreError> {
        let name = nonempty(name.into())?;
        self.check_filter(&filter)?;
        let id = ViewId(self.next_view_id);
        self.next_view_id = self
            .next_view_id
            .checked_add(1)
            .ok_or_else(|| CoreError::CorruptData("view ID space exhausted".into()))?;
        self.views.insert(
            id,
            SavedView {
                id,
                uuid,
                name,
                filter,
                group,
                order,
                hotkey,
            },
        );
        Ok(id)
    }

    pub fn update_saved_view(
        &mut self,
        id: ViewId,
        name: impl Into<String>,
        filter: ViewFilter,
    ) -> Result<(), CoreError> {
        let name = nonempty(name.into())?;
        self.check_filter(&filter)?;
        let view = self.views.get_mut(&id).ok_or(CoreError::ViewNotFound(id))?;
        view.name = name;
        view.filter = filter;
        Ok(())
    }

    pub fn update_saved_view_full(
        &mut self,
        id: ViewId,
        name: impl Into<String>,
        filter: ViewFilter,
        group: Option<String>,
        order: i32,
        hotkey: Option<String>,
    ) -> Result<(), CoreError> {
        let name = nonempty(name.into())?;
        self.check_filter(&filter)?;
        let view = self.views.get_mut(&id).ok_or(CoreError::ViewNotFound(id))?;
        view.name = name;
        view.filter = filter;
        view.group = group;
        view.order = order;
        view.hotkey = hotkey;
        Ok(())
    }

    pub fn duplicate_saved_view(&mut self, id: ViewId) -> Result<ViewId, CoreError> {
        let view = self
            .views
            .get(&id)
            .ok_or(CoreError::ViewNotFound(id))?
            .clone();
        let copy_name = format!("{} (copy)", view.name);
        let new_id = ViewId(self.next_view_id);
        self.next_view_id = self
            .next_view_id
            .checked_add(1)
            .ok_or_else(|| CoreError::CorruptData("view ID space exhausted".into()))?;
        self.views.insert(
            new_id,
            SavedView {
                id: new_id,
                uuid: Uuid::new_v4(),
                name: copy_name,
                filter: view.filter,
                group: view.group,
                order: view.order.saturating_add(1),
                hotkey: None,
            },
        );
        Ok(new_id)
    }

    pub fn export_saved_views_json(&self, ids: Option<&[ViewId]>) -> Result<String, CoreError> {
        let mut views = Vec::new();
        match ids {
            Some(selected) => {
                for id in selected {
                    let view = self.views.get(id).ok_or(CoreError::ViewNotFound(*id))?;
                    views.push(SavedViewExport {
                        name: view.name.clone(),
                        filter: view.filter.clone(),
                        group: view.group.clone(),
                        order: view.order,
                        hotkey: view.hotkey.clone(),
                    });
                }
            }
            None => {
                for view in self.views.values() {
                    views.push(SavedViewExport {
                        name: view.name.clone(),
                        filter: view.filter.clone(),
                        group: view.group.clone(),
                        order: view.order,
                        hotkey: view.hotkey.clone(),
                    });
                }
            }
        }
        let package = SavedViewsExportPackage {
            format: "mlocraft-views-v1".into(),
            exported_at: chrono::Utc::now().to_rfc3339(),
            views,
        };
        serde_json::to_string_pretty(&package).map_err(Into::into)
    }

    pub fn parse_saved_views_export_json(
        json_str: &str,
    ) -> Result<Vec<SavedViewExport>, CoreError> {
        if let Ok(pkg) = serde_json::from_str::<SavedViewsExportPackage>(json_str) {
            return Ok(pkg.views);
        }
        if let Ok(views) = serde_json::from_str::<Vec<SavedViewExport>>(json_str) {
            return Ok(views);
        }
        if let Ok(single) = serde_json::from_str::<SavedViewExport>(json_str) {
            return Ok(vec![single]);
        }
        Err(CoreError::CorruptData(
            "Invalid views export JSON format".into(),
        ))
    }

    pub fn import_saved_views(
        &mut self,
        views: Vec<SavedViewExport>,
    ) -> Result<Vec<ViewId>, CoreError> {
        let mut created_ids = Vec::new();
        for exp in views {
            let name = nonempty(exp.name)?;
            let mut filter = exp.filter;
            filter
                .contexts
                .retain(|cid| self.contexts.contains_key(cid));
            if let Some(flag) = filter.flag {
                if !self.flags.contains_key(&flag) {
                    filter.flag = None;
                }
            }
            filter.flags.retain(|fid| self.flags.contains_key(fid));
            let id = ViewId(self.next_view_id);
            self.next_view_id = self
                .next_view_id
                .checked_add(1)
                .ok_or_else(|| CoreError::CorruptData("view ID space exhausted".into()))?;
            self.views.insert(
                id,
                SavedView {
                    id,
                    uuid: Uuid::new_v4(),
                    name,
                    filter,
                    group: exp.group,
                    order: exp.order,
                    hotkey: exp.hotkey,
                },
            );
            created_ids.push(id);
        }
        Ok(created_ids)
    }

    pub fn remove_saved_view(&mut self, id: ViewId) -> Result<(), CoreError> {
        self.views
            .remove(&id)
            .map(|_| ())
            .ok_or(CoreError::ViewNotFound(id))
    }

    pub fn query_saved_view(&self, id: ViewId, today: NaiveDate) -> Result<Vec<TaskId>, CoreError> {
        let view = self.views.get(&id).ok_or(CoreError::ViewNotFound(id))?;
        Ok(self.query(&view.filter, today))
    }

    pub fn query_saved_view_tree(
        &self,
        id: ViewId,
        today: NaiveDate,
    ) -> Result<FilteredTree, CoreError> {
        let view = self.views.get(&id).ok_or(CoreError::ViewNotFound(id))?;
        Ok(self.filtered_tree(&view.filter, today))
    }

    // ==========================================
    // F35: Multi-Pane Dashboards
    // ==========================================
}
