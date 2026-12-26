use std::num::NonZero;

use pdf_oxide::{
    Destination, OutlineItem,
    writer::{OutlineBuilder, OutlineItem as WriterOutlineItem},
};

use super::{PageOutbound, TocError};

#[derive(Debug)]
pub struct Toc<O>(pub(crate) Vec<O>);

#[derive(Debug)]
pub struct UserOutline<'toc> {
    pub title: &'toc str,
    pub page: NonZero<usize>,
    pub children: Vec<UserOutline<'toc>>,
}

impl From<UserOutline<'_>> for WriterOutlineItem {
    fn from(user: UserOutline<'_>) -> Self {
        let mut item = WriterOutlineItem::new(user.title, user.page.get() - 1); // 1-based to 0-based
        for child in user.children {
            item.add_child(child.into());
        }
        item
    }
}

impl From<Toc<UserOutline<'_>>> for OutlineBuilder {
    fn from(user: Toc<UserOutline<'_>>) -> Self {
        let mut builder = OutlineBuilder::new();
        for item in user.0 {
            builder.add_item(item.into());
        }
        builder
    }
}

impl Toc<UserOutline<'_>> {
    pub fn verify(&self) -> Result<(), TocError> {
        fn verify_impl(outlines: &[UserOutline<'_>], pre_page: &mut usize) -> Result<(), TocError> {
            for outline in outlines {
                if outline.page.get() < *pre_page {
                    return Err(TocError::new(outline.title, *pre_page));
                }

                *pre_page = outline.page.get();

                if !outline.children.is_empty() {
                    verify_impl(&outline.children, pre_page)?;
                }
            }

            Ok(())
        }

        verify_impl(&self.0, &mut 0)
    }

    pub fn offset_pages(&mut self, count: isize) -> Result<(), PageOutbound> {
        fn offset_pages_impl(
            outlines: &mut [UserOutline<'_>],
            count: isize,
        ) -> Result<(), PageOutbound> {
            for outline in outlines {
                let page = outline.page.get() as isize;

                let new_page = page + count;
                if new_page > 0 {
                    outline.page = unsafe { NonZero::new_unchecked(new_page as usize) };
                } else {
                    return Err(PageOutbound {
                        page: outline.page.get(),
                        offset: count,
                    });
                }

                if !outline.children.is_empty() {
                    offset_pages_impl(&mut outline.children, count)?;
                }
            }

            Ok(())
        }

        offset_pages_impl(&mut self.0, count)
    }
}

impl Toc<OutlineItem> {
    pub fn verify(&self) -> Result<(), TocError> {
        fn verify_impl(outlines: &[OutlineItem], pre_page: &mut usize) -> Result<(), TocError> {
            for outline in outlines {
                let Some(Destination::PageIndex(page)) = outline.dest else {
                    return Err(TocError::new(&outline.title, *pre_page));
                };

                if page < *pre_page {
                    return Err(TocError::new(&outline.title, *pre_page));
                }

                *pre_page = page;

                if !outline.children.is_empty() {
                    verify_impl(&outline.children, pre_page)?;
                }
            }

            Ok(())
        }

        verify_impl(&self.0, &mut 0)
    }

    pub fn offset_pages(&mut self, count: isize) {
        fn offset_pages_impl(outlines: &mut [OutlineItem], count: isize) {
            for outline in outlines {
                if let Some(Destination::PageIndex(page)) = outline.dest {
                    let new_page = page as isize + count;

                    // NOTE: page count from 0; if offset goes outbound, set the page to `None`
                    outline.dest =
                        (new_page >= 0).then_some(Destination::PageIndex(new_page as usize));
                }

                if !outline.children.is_empty() {
                    offset_pages_impl(&mut outline.children, count);
                }
            }
        }

        offset_pages_impl(&mut self.0, count)
    }
}
