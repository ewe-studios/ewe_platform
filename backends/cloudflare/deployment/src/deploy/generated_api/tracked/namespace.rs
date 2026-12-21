//! Check pagination metadata from the namespace list.

use std::collections::HashMap;

use serde_json::Value;

use crate::deploy::DeployError;

use super::conflict;

#[derive(Default)]
pub(super) struct Pagination {
    pages: Option<u64>,
    per_page: Option<u64>,
    total_count: Option<u64>,
    seen: u64,
}

impl Pagination {
    pub(super) fn has_next(
        &mut self,
        info: Option<&HashMap<String, Value>>,
        page: u64,
        records: usize,
    ) -> Result<bool, DeployError> {
        let info =
            info.ok_or_else(|| conflict("Cloudflare omitted namespace pagination metadata"))?;
        let read = |name| {
            info.get(name)
                .map(|value| value.as_u64().ok_or_else(inconsistent))
                .transpose()
        };
        let declared_page = read("page")?;
        let count = read("count")?;
        let per_page = read("per_page")?;
        let total_count = read("total_count")?;
        let total_pages = read("total_pages")?;
        let records = u64::try_from(records).map_err(|_| inconsistent())?;
        let seen = self.seen.checked_add(records).ok_or_else(inconsistent)?;

        if page == 0
            || declared_page.is_some_and(|value| value != page)
            || count.is_some_and(|value| value != records)
            || per_page.is_some_and(|value| value == 0 || records > value)
        {
            return Err(inconsistent());
        }

        if total_pages.is_none()
            && (declared_page.is_none()
                || count.is_none()
                || per_page.is_none()
                || total_count.is_none())
        {
            return Err(conflict("Cloudflare omitted namespace pagination metadata"));
        }

        let page_size = agree(self.per_page, per_page)?;
        let total = agree(self.total_count, total_count)?;
        let calculated_pages = total.zip(page_size).map(|(total, size)| {
            let pages = total.div_ceil(size);
            if total_pages == Some(1) {
                pages.max(1)
            } else {
                pages
            }
        });
        let pages = agree(calculated_pages, total_pages)?.ok_or_else(inconsistent)?;
        let has_next = page < pages;
        if self.pages.is_some_and(|previous| previous != pages)
            || page > pages.max(1)
            || (records == 0 && (has_next || page > 1))
            || (pages == 0 && records != 0)
            || page_size.is_some_and(|size| {
                (page - 1).checked_mul(size) != Some(self.seen)
                    || records > size
                    || (has_next && records != size)
            })
            || total.is_some_and(|total| {
                if has_next {
                    seen >= total
                } else {
                    seen != total
                }
            })
        {
            return Err(inconsistent());
        }

        self.pages = Some(pages);
        self.per_page = page_size;
        self.total_count = total;
        self.seen = seen;
        Ok(has_next)
    }
}

fn agree(previous: Option<u64>, current: Option<u64>) -> Result<Option<u64>, DeployError> {
    match (previous, current) {
        (Some(previous), Some(current)) if previous != current => Err(inconsistent()),
        _ => Ok(previous.or(current)),
    }
}

fn inconsistent() -> DeployError {
    conflict("Cloudflare returned inconsistent namespace pagination metadata")
}
