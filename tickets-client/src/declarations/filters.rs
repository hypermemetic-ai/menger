#[doc(hidden)]
#[macro_export]
macro_rules! declare_filters {
    ($server_cfg:tt) => {
/// Saved filters — `tickets.filters.<method>`: a name and a filter, listed, saved, renamed, deleted and checked.
#[plexus_macros::activation(
    server_cfg = $server_cfg,
    auth = "required",
    request = MengerRequest,
    typed_params,
    roles(
        viewer = ["list", "get", "check"],
        editor = [viewer, "save", "rename", "delete"],
    )
)]
impl FiltersActivation {
    /// Every saved filter of the caller's organization, by name: its filter, how many tickets in reach it admits, who saved it and when (`Needs you` among them until one is saved under that name).
    #[plexus_macros::method(group = "filters")]
    pub async fn list(&self, #[from_auth(self.access.verify)] user: VerifiedUser) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        futures::stream::iter(read(&self.store, &user, |org| Ok(self.store.saved_filters(org))))
    }

    /// One saved filter, by name (matched by its slug: `Open Builds` is `open-builds`), with its count; an in-band error when there is none.
    #[plexus_macros::method(group = "filters", example(note = "one saved filter", params = r#"{"name": "Shipped today"}"#))]
    pub async fn get(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The filter's name, e.g. 'Shipped today'.
        name: FilterName,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        futures::stream::iter(read(&self.store, &user, |org| self.store.saved_filter(org, &name).map(|f| vec![f])))
    }

    /// Save a filter under a name in the caller's organization — new, or replacing the one of that name (who first saved it is kept). Refused in band, nothing written: a filter the language cannot read (the chunk and where it stands are named), one holding `text`, a `saved "…"` that names none or makes a cycle. Yields filter_saved with the row.
    #[plexus_macros::method(
        group = "filters",
        example(note = "save a filter", params = r#"{"name": "Shipped today", "filter": "deployed app-prod today"}"#)
    )]
    pub async fn save(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The filter's name, e.g. 'Shipped today'; saving under a name that exists replaces it.
        name: FilterName,
        /// The filter, in FILTER-3's language, e.g. 'deployed app-prod today'.
        filter: FilterSource,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        write(self.store.clone(), user, move |store, on, org, by| async move {
            store.save_filter(on, &org, &name, &filter, by).await.map(|(f, _)| TicketsEvent::FilterSaved { filter: f, renamed_from: None })
        })
    }

    /// Give a saved filter another name, keeping its filter and who saved it; refused in band when the new name is another filter's. Yields filter_saved with `renamed_from`; a watch hears it and then filter_deleted with the old name. A filter that names the old name stops resolving.
    #[plexus_macros::method(group = "filters")]
    pub async fn rename(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The filter's name now.
        name: FilterName,
        /// The name it takes.
        to: FilterName,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        write(self.store.clone(), user, move |store, on, org, _| async move {
            let was = store.saved_filter(&org, &name)?.name;
            store.rename_filter(on, &org, &name, &to).await.map(|f| TicketsEvent::FilterSaved { filter: f, renamed_from: Some(was) })
        })
    }

    /// Delete a saved filter by name; an in-band error when there is none. Yields filter_deleted. A filter that names it stops resolving.
    #[plexus_macros::method(group = "filters")]
    pub async fn delete(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The filter's name.
        name: FilterName,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        write(self.store.clone(), user, move |store, on, org, _| async move {
            store.delete_filter(on, &org, &name).await.map(|name| TicketsEvent::FilterDeleted { name })
        })
    }

    /// Read a filter without saving it: yields filter_checked with the filter as canonical text and how many tickets in reach it admits — or an in-band error naming the chunk and where it stands, a name that does not resolve, a cycle. Writes nothing.
    #[plexus_macros::method(group = "filters", example(note = "check a filter", params = r#"{"filter": "deployed app-prod today"}"#))]
    pub async fn check(
        &self,
        #[from_auth(self.access.verify)] user: VerifiedUser,
        /// The filter, in FILTER-3's language.
        filter: FilterSource,
    ) -> impl Stream<Item = TicketsEvent> + Send + 'static {
        let one = match self.store.check_filter(None, &filter) {
            Ok(f) => counted(&self.store, &user, f.format()).map(|c| TicketsEvent::FilterChecked { filter: f.format(), count: c.unwrap_or(0) }),
            Err(e) => Err(e),
        };
        futures::stream::iter([one.unwrap_or_else(refused)])
    }
}
    };
}
