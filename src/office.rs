use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use anyhow::Result;
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfficeSuite {
    pub word_processor: WordProcessor,
    pub spreadsheet: Spreadsheet,
    pub presentation: Presentation,
    pub recent_documents: Vec<DocumentInfo>,
    pub templates: Vec<Template>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentInfo {
    pub id: String,
    pub name: String,
    pub document_type: DocumentType,
    pub path: String,
    pub last_modified: DateTime<Utc>,
    pub size: u64,
    pub author: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DocumentType {
    Document,
    Spreadsheet,
    Presentation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Template {
    pub id: String,
    pub name: String,
    pub description: String,
    pub document_type: DocumentType,
    pub preview_path: Option<String>,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordProcessor {
    pub current_document: Option<Document>,
    pub formatting_options: FormattingOptions,
    pub spell_check_enabled: bool,
    pub auto_save_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    pub title: String,
    pub content: String,
    pub metadata: DocumentMetadata,
    pub paragraphs: Vec<Paragraph>,
    pub word_count: usize,
    pub page_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentMetadata {
    pub author: String,
    pub created: DateTime<Utc>,
    pub modified: DateTime<Utc>,
    pub version: u32,
    pub language: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Paragraph {
    pub id: String,
    pub text: String,
    pub style: ParagraphStyle,
    pub alignment: TextAlignment,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParagraphStyle {
    pub font_family: String,
    pub font_size: u16,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub color: String,
    pub background_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TextAlignment {
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FormattingOptions {
    pub default_font: String,
    pub default_font_size: u16,
    pub default_line_spacing: f32,
    pub margin_top: u16,
    pub margin_bottom: u16,
    pub margin_left: u16,
    pub margin_right: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Spreadsheet {
    pub current_workbook: Option<Workbook>,
    pub calculation_mode: CalculationMode,
    pub precision: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workbook {
    pub id: String,
    pub name: String,
    pub worksheets: Vec<Worksheet>,
    pub metadata: DocumentMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Worksheet {
    pub id: String,
    pub name: String,
    pub cells: HashMap<String, Cell>,
    pub column_widths: HashMap<String, u16>,
    pub row_heights: HashMap<u32, u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cell {
    pub value: CellValue,
    pub formula: Option<String>,
    pub style: CellStyle,
    pub comment: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CellValue {
    Text(String),
    Number(f64),
    Boolean(bool),
    Date(DateTime<Utc>),
    Empty,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellStyle {
    pub font_family: String,
    pub font_size: u16,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub color: String,
    pub background_color: Option<String>,
    pub border: Option<BorderStyle>,
    pub alignment: CellAlignment,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BorderStyle {
    pub top: bool,
    pub bottom: bool,
    pub left: bool,
    pub right: bool,
    pub color: String,
    pub width: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CellAlignment {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CalculationMode {
    Automatic,
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Presentation {
    pub current_presentation: Option<PresentationDoc>,
    pub slide_transition: SlideTransition,
    pub presenter_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresentationDoc {
    pub id: String,
    pub title: String,
    pub slides: Vec<Slide>,
    pub metadata: DocumentMetadata,
    pub theme: PresentationTheme,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Slide {
    pub id: String,
    pub title: String,
    pub content: Vec<SlideElement>,
    pub notes: String,
    pub layout: SlideLayout,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SlideElement {
    Text(TextElement),
    Image(ImageElement),
    Shape(ShapeElement),
    Chart(ChartElement),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextElement {
    pub id: String,
    pub content: String,
    pub style: ParagraphStyle,
    pub position: ElementPosition,
    pub size: ElementSize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageElement {
    pub id: String,
    pub path: String,
    pub alt_text: String,
    pub position: ElementPosition,
    pub size: ElementSize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShapeElement {
    pub id: String,
    pub shape_type: ShapeType,
    pub fill_color: String,
    pub border_color: String,
    pub position: ElementPosition,
    pub size: ElementSize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartElement {
    pub id: String,
    pub chart_type: ChartType,
    pub data: Vec<ChartData>,
    pub title: String,
    pub position: ElementPosition,
    pub size: ElementSize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ShapeType {
    Rectangle,
    Circle,
    Triangle,
    Arrow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ChartType {
    Bar,
    Line,
    Pie,
    Scatter,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartData {
    pub label: String,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementPosition {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementSize {
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SlideLayout {
    Title,
    TitleAndContent,
    TwoContent,
    Blank,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresentationTheme {
    pub name: String,
    pub primary_color: String,
    pub secondary_color: String,
    pub background_color: String,
    pub text_color: String,
    pub font_family: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SlideTransition {
    None,
    Fade,
    Slide,
    Zoom,
    Flip,
}

impl OfficeSuite {
    pub fn new() -> Self {
        Self {
            word_processor: WordProcessor::new(),
            spreadsheet: Spreadsheet::new(),
            presentation: Presentation::new(),
            recent_documents: Vec::new(),
            templates: Self::default_templates(),
        }
    }

    fn default_templates() -> Vec<Template> {
        vec![
            Template {
                id: Uuid::new_v4().to_string(),
                name: "Blank Document".to_string(),
                description: "Start with a blank document".to_string(),
                document_type: DocumentType::Document,
                preview_path: None,
                category: "General".to_string(),
            },
            Template {
                id: Uuid::new_v4().to_string(),
                name: "Business Letter".to_string(),
                description: "Professional business letter template".to_string(),
                document_type: DocumentType::Document,
                preview_path: None,
                category: "Business".to_string(),
            },
            Template {
                id: Uuid::new_v4().to_string(),
                name: "Budget Spreadsheet".to_string(),
                description: "Personal or business budget tracker".to_string(),
                document_type: DocumentType::Spreadsheet,
                preview_path: None,
                category: "Finance".to_string(),
            },
            Template {
                id: Uuid::new_v4().to_string(),
                name: "Business Presentation".to_string(),
                description: "Professional presentation template".to_string(),
                document_type: DocumentType::Presentation,
                preview_path: None,
                category: "Business".to_string(),
            },
        ]
    }

    pub fn create_document(&mut self, template_id: &str) -> Result<String> {
        let document_id = Uuid::new_v4().to_string();
        
        if let Some(template) = self.templates.iter().find(|t| t.id == template_id) {
            match template.document_type {
                DocumentType::Document => {
                    let document = Document::new(&template.name);
                    self.word_processor.current_document = Some(document);
                }
                DocumentType::Spreadsheet => {
                    let workbook = Workbook::new(&template.name);
                    self.spreadsheet.current_workbook = Some(workbook);
                }
                DocumentType::Presentation => {
                    let presentation = PresentationDoc::new(&template.name);
                    self.presentation.current_presentation = Some(presentation);
                }
            }

            self.recent_documents.push(DocumentInfo {
                id: document_id.clone(),
                name: template.name.clone(),
                document_type: template.document_type.clone(),
                path: format!("/tmp/{}.doc", document_id),
                last_modified: Utc::now(),
                size: 0,
                author: "User".to_string(),
            });
        }

        Ok(document_id)
    }

    pub fn open_document(&mut self, _path: &str) -> Result<()> {
        Ok(())
    }

    pub fn save_document(&mut self, _document_id: &str, _path: &str) -> Result<()> {
        Ok(())
    }

    pub fn get_recent_documents(&self) -> &Vec<DocumentInfo> {
        &self.recent_documents
    }
}

impl WordProcessor {
    pub fn new() -> Self {
        Self {
            current_document: None,
            formatting_options: FormattingOptions {
                default_font: "Arial".to_string(),
                default_font_size: 12,
                default_line_spacing: 1.15,
                margin_top: 72,
                margin_bottom: 72,
                margin_left: 90,
                margin_right: 90,
            },
            spell_check_enabled: true,
            auto_save_enabled: true,
        }
    }

    pub fn insert_text(&mut self, text: &str) -> Result<()> {
        if let Some(ref mut doc) = self.current_document {
            doc.content.push_str(text);
            doc.word_count = doc.content.split_whitespace().count();
            doc.metadata.modified = Utc::now();
        }
        Ok(())
    }

    pub fn format_text(&mut self, _start: usize, _end: usize, _style: ParagraphStyle) -> Result<()> {
        Ok(())
    }
}

impl Document {
    pub fn new(title: &str) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title: title.to_string(),
            content: String::new(),
            metadata: DocumentMetadata {
                author: "User".to_string(),
                created: Utc::now(),
                modified: Utc::now(),
                version: 1,
                language: "en-US".to_string(),
                tags: Vec::new(),
            },
            paragraphs: Vec::new(),
            word_count: 0,
            page_count: 1,
        }
    }
}

impl Spreadsheet {
    pub fn new() -> Self {
        Self {
            current_workbook: None,
            calculation_mode: CalculationMode::Automatic,
            precision: 2,
        }
    }

    pub fn set_cell_value(&mut self, worksheet_id: &str, cell_address: &str, value: CellValue) -> Result<()> {
        if let Some(ref mut workbook) = self.current_workbook {
            if let Some(worksheet) = workbook.worksheets.iter_mut().find(|ws| ws.id == worksheet_id) {
                let cell = Cell {
                    value,
                    formula: None,
                    style: CellStyle::default(),
                    comment: None,
                };
                worksheet.cells.insert(cell_address.to_string(), cell);
            }
        }
        Ok(())
    }

    pub fn calculate(&mut self) -> Result<()> {
        Ok(())
    }
}

impl Workbook {
    pub fn new(name: &str) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            worksheets: vec![Worksheet::new("Sheet1")],
            metadata: DocumentMetadata {
                author: "User".to_string(),
                created: Utc::now(),
                modified: Utc::now(),
                version: 1,
                language: "en-US".to_string(),
                tags: Vec::new(),
            },
        }
    }
}

impl Worksheet {
    pub fn new(name: &str) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            cells: HashMap::new(),
            column_widths: HashMap::new(),
            row_heights: HashMap::new(),
        }
    }
}

impl CellStyle {
    pub fn default() -> Self {
        Self {
            font_family: "Arial".to_string(),
            font_size: 11,
            bold: false,
            italic: false,
            underline: false,
            color: "#000000".to_string(),
            background_color: None,
            border: None,
            alignment: CellAlignment::Left,
        }
    }
}

impl Presentation {
    pub fn new() -> Self {
        Self {
            current_presentation: None,
            slide_transition: SlideTransition::None,
            presenter_mode: false,
        }
    }

    pub fn add_slide(&mut self, layout: SlideLayout) -> Result<String> {
        if let Some(ref mut presentation) = self.current_presentation {
            let slide = Slide {
                id: Uuid::new_v4().to_string(),
                title: format!("Slide {}", presentation.slides.len() + 1),
                content: Vec::new(),
                notes: String::new(),
                layout,
            };
            let slide_id = slide.id.clone();
            presentation.slides.push(slide);
            Ok(slide_id)
        } else {
            Err(anyhow::anyhow!("No presentation is currently open"))
        }
    }

    pub fn start_slideshow(&mut self) -> Result<()> {
        self.presenter_mode = true;
        Ok(())
    }

    pub fn stop_slideshow(&mut self) -> Result<()> {
        self.presenter_mode = false;
        Ok(())
    }
}

impl PresentationDoc {
    pub fn new(title: &str) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title: title.to_string(),
            slides: vec![Slide {
                id: Uuid::new_v4().to_string(),
                title: "Title Slide".to_string(),
                content: Vec::new(),
                notes: String::new(),
                layout: SlideLayout::Title,
            }],
            metadata: DocumentMetadata {
                author: "User".to_string(),
                created: Utc::now(),
                modified: Utc::now(),
                version: 1,
                language: "en-US".to_string(),
                tags: Vec::new(),
            },
            theme: PresentationTheme {
                name: "Default".to_string(),
                primary_color: "#1F4788".to_string(),
                secondary_color: "#FFFFFF".to_string(),
                background_color: "#FFFFFF".to_string(),
                text_color: "#000000".to_string(),
                font_family: "Arial".to_string(),
            },
        }
    }
}