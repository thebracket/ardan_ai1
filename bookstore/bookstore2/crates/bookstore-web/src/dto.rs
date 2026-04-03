//! JSON request and response models for the bookstore API.

use bookstore_domain::{Author, BookDetails, BookSummary, CreateAuthor, CreateBook, Tag, UpdateAuthor, UpdateBook};
use serde::{Deserialize, Serialize};

/// Represents a serialized author.
#[derive(Debug, Clone, Serialize)]
pub struct AuthorDto {
    /// The unique author identifier.
    pub id: i64,
    /// The author display name.
    pub name: String,
}

/// Represents a serialized tag.
#[derive(Debug, Clone, Serialize)]
pub struct TagDto {
    /// The unique tag identifier.
    pub id: i64,
    /// The normalized tag value.
    pub tag: String,
}

/// Represents the summary view of a book returned by the API.
#[derive(Debug, Clone, Serialize)]
pub struct BookSummaryDto {
    /// The unique book identifier.
    pub id: i64,
    /// The primary book title.
    pub title: String,
    /// The associated authors.
    pub authors: Vec<AuthorDto>,
    /// The associated tags.
    pub tags: Vec<TagDto>,
}

/// Represents the detailed view of a book returned by the API.
#[derive(Debug, Clone, Serialize)]
pub struct BookDetailsDto {
    /// The unique book identifier.
    pub id: i64,
    /// The primary book title.
    pub title: String,
    /// The optional subtitle.
    pub subtitle: Option<String>,
    /// The longer book description.
    pub description: String,
    /// The ISBN value.
    pub isbn: String,
    /// The associated authors.
    pub authors: Vec<AuthorDto>,
    /// The associated tags.
    pub tags: Vec<TagDto>,
}

/// Represents the JSON body used to create a book.
#[derive(Debug, Clone, Deserialize)]
pub struct CreateBookDto {
    /// The primary book title.
    pub title: String,
    /// The optional subtitle.
    pub subtitle: Option<String>,
    /// The longer book description.
    pub description: String,
    /// The ISBN value.
    pub isbn: String,
    /// The associated author identifiers.
    #[serde(default)]
    pub author_ids: Vec<i64>,
    /// The associated tags.
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Represents the JSON body used to update a book.
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateBookDto {
    /// The unique book identifier.
    pub id: i64,
    /// The primary book title.
    pub title: String,
    /// The optional subtitle.
    pub subtitle: Option<String>,
    /// The longer book description.
    pub description: String,
    /// The ISBN value.
    pub isbn: String,
    /// The associated author identifiers.
    #[serde(default)]
    pub author_ids: Vec<i64>,
    /// The associated tags.
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Represents the JSON body used to create an author.
#[derive(Debug, Clone, Deserialize)]
pub struct CreateAuthorDto {
    /// The author display name.
    pub name: String,
}

/// Represents the JSON body used to update an author.
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateAuthorDto {
    /// The unique author identifier.
    pub id: i64,
    /// The updated author display name.
    pub name: String,
}

/// Represents the JSON body used to create a book-author association.
#[derive(Debug, Clone, Deserialize)]
pub struct BookAuthorLinkDto {
    /// The unique book identifier.
    pub book_id: i64,
    /// The unique author identifier.
    pub author_id: i64,
}

/// Represents the JSON body used to create a book-tag association.
#[derive(Debug, Clone, Deserialize)]
pub struct BookTagLinkDto {
    /// The unique book identifier.
    pub book_id: i64,
    /// The tag to associate.
    pub tag: String,
}

impl From<Author> for AuthorDto {
    fn from(value: Author) -> Self {
        Self {
            id: value.id,
            name: value.name,
        }
    }
}

impl From<Tag> for TagDto {
    fn from(value: Tag) -> Self {
        Self {
            id: value.id,
            tag: value.tag,
        }
    }
}

impl From<BookSummary> for BookSummaryDto {
    fn from(value: BookSummary) -> Self {
        Self {
            id: value.id,
            title: value.title,
            authors: value.authors.into_iter().map(AuthorDto::from).collect(),
            tags: value.tags.into_iter().map(TagDto::from).collect(),
        }
    }
}

impl From<BookDetails> for BookDetailsDto {
    fn from(value: BookDetails) -> Self {
        Self {
            id: value.id,
            title: value.title,
            subtitle: value.subtitle,
            description: value.description,
            isbn: value.isbn,
            authors: value.authors.into_iter().map(AuthorDto::from).collect(),
            tags: value.tags.into_iter().map(TagDto::from).collect(),
        }
    }
}

impl From<CreateBookDto> for CreateBook {
    fn from(value: CreateBookDto) -> Self {
        Self {
            title: value.title,
            subtitle: value.subtitle,
            description: value.description,
            isbn: value.isbn,
            author_ids: value.author_ids,
            tags: value.tags,
        }
    }
}

impl From<UpdateBookDto> for UpdateBook {
    fn from(value: UpdateBookDto) -> Self {
        Self {
            id: value.id,
            title: value.title,
            subtitle: value.subtitle,
            description: value.description,
            isbn: value.isbn,
            author_ids: value.author_ids,
            tags: value.tags,
        }
    }
}

impl From<CreateAuthorDto> for CreateAuthor {
    fn from(value: CreateAuthorDto) -> Self {
        Self { name: value.name }
    }
}

impl From<UpdateAuthorDto> for UpdateAuthor {
    fn from(value: UpdateAuthorDto) -> Self {
        Self {
            id: value.id,
            name: value.name,
        }
    }
}
