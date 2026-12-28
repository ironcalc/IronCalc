use ironcalc_base::types::{Color, Styles, Workbook};

use crate::export::{
    dxfs_styles::get_dxfs_xml,
    styles_util::{get_alignment, get_border_xml, get_fill_xml},
};

use super::{escape::escape_xml, xml_constants::XML_DECLARATION};

fn get_fonts_xml(styles: &Styles) -> String {
    let fonts = &styles.fonts;
    let mut fonts_str: Vec<String> = vec![];
    for font in fonts {
        // The order of the children is fixed by the schema (CT_Font):
        // b, i, strike, u, sz, color, name, family, scheme
        let size = format!("<sz val=\"{}\"/>", font.sz);
        let color = match &font.color {
            Color::Rgb(s) => format!("<color rgb=\"FF{}\"/>", s.trim_start_matches('#')),
            Color::Theme(idx, tint) => {
                if *tint == 0.0 {
                    format!("<color theme=\"{idx}\"/>")
                } else {
                    format!("<color theme=\"{idx}\" tint=\"{}\"/>", tint)
                }
            }
            Color::None => "".to_string(),
        };
        let name = format!("<name val=\"{}\"/>", escape_xml(&font.name));
        let bold = if font.b { "<b/>" } else { "" };
        let italic = if font.i { "<i/>" } else { "" };
        let underline = if font.u { "<u/>" } else { "" };
        let strike = if font.strike { "<strike/>" } else { "" };
        let family = format!("<family val=\"{}\"/>", font.family);
        let scheme = format!("<scheme val=\"{}\"/>", font.scheme);
        fonts_str.push(format!(
            "<font>\
                {bold}\
                {italic}\
                {strike}\
                {underline}\
                {size}\
                {color}\
                {name}\
                {family}\
                {scheme}\
             </font>"
        ));
    }
    let font_count = fonts.len();
    format!(
        "<fonts count=\"{font_count}\">{}</fonts>",
        fonts_str.join("")
    )
}

fn get_fills_xml(styles: &Styles) -> String {
    let fills = &styles.fills;
    // The first two fills must be the default fills
    let mut fills_str = vec![
        "<fill><patternFill patternType=\"none\"/></fill>".to_string(),
        "<fill><patternFill patternType=\"gray125\"/></fill>".to_string(),
    ];
    let mut fill_count = 0;
    for fill in fills {
        if fill_count < 2 {
            fill_count += 1;
            continue;
        } else {
            fills_str.push(get_fill_xml(fill));
        }
        fill_count += 1;
    }
    let fill_count = fills.len();
    format!(
        "<fills count=\"{fill_count}\">{}</fills>",
        fills_str.join("")
    )
}

fn get_borders_xml(styles: &Styles) -> String {
    let borders = &styles.borders;
    let mut borders_str: Vec<String> = vec![];
    let border_count = borders.len();
    for border in borders {
        borders_str.push(get_border_xml(border));
    }
    format!(
        "<borders count=\"{border_count}\">{}</borders>",
        borders_str.join("")
    )
}

// <numFmts count="1">
//   <numFmt numFmtId="164" formatCode="##,#00;[Blue]\-\-#,##0"/>
// </numFmts>
fn get_cell_number_formats_xml(styles: &Styles) -> String {
    let num_fmts = &styles.num_fmts;
    let mut num_fmts_str: Vec<String> = vec![];
    let num_fmt_count = num_fmts.len();
    for num_fmt in num_fmts {
        let num_fmt_id = num_fmt.num_fmt_id;
        let format_code = &num_fmt.format_code;
        let format_code = escape_xml(format_code);
        num_fmts_str.push(format!(
            "<numFmt numFmtId=\"{num_fmt_id}\" formatCode=\"{format_code}\"/>"
        ));
    }
    if num_fmt_count == 0 {
        return "".to_string();
    }
    format!(
        "<numFmts count=\"{num_fmt_count}\">{}</numFmts>",
        num_fmts_str.join("")
    )
}

fn get_cell_style_xfs_xml(styles: &Styles) -> String {
    let cell_style_xfs = &styles.cell_style_xfs;
    let mut cell_style_str: Vec<String> = vec![];
    for cell_style_xf in cell_style_xfs {
        let border_id = cell_style_xf.border_id;
        let fill_id = cell_style_xf.fill_id;
        let font_id = cell_style_xf.font_id;
        let num_fmt_id = cell_style_xf.num_fmt_id;
        let apply_alignment_str = if !cell_style_xf.apply_alignment {
            r#" applyAlignment="0""#
        } else {
            ""
        };
        let apply_font_str = if !cell_style_xf.apply_font {
            r#" applyFont="0""#
        } else {
            ""
        };
        let apply_fill_str = if !cell_style_xf.apply_fill {
            r#" applyFill="0""#
        } else {
            ""
        };
        let apply_number_format_str = if !cell_style_xf.apply_number_format {
            r#" applyNumberFormat="0""#
        } else {
            ""
        };
        let apply_border_str = if !cell_style_xf.apply_border {
            r#" applyBorder="0""#
        } else {
            ""
        };
        cell_style_str.push(format!(
            "<xf \
              borderId=\"{border_id}\" \
              fillId=\"{fill_id}\" \
              fontId=\"{font_id}\" \
              numFmtId=\"{num_fmt_id}\"\
              {apply_alignment_str}\
              {apply_font_str}\
              {apply_fill_str}\
              {apply_number_format_str}\
              {apply_border_str}/>"
        ));
    }
    let style_count = cell_style_xfs.len();
    format!(
        "<cellStyleXfs count=\"{style_count}\">{}</cellStyleXfs>",
        cell_style_str.join("")
    )
}

fn get_cell_xfs_xml(styles: &Styles) -> String {
    let cell_xfs = &styles.cell_xfs;
    let mut cell_xfs_str: Vec<String> = vec![];
    for cell_xf in cell_xfs {
        let xf_id = cell_xf.xf_id;
        let border_id = cell_xf.border_id;
        let fill_id = cell_xf.fill_id;
        let font_id = cell_xf.font_id;
        let num_fmt_id = cell_xf.num_fmt_id;
        let quote_prefix_str = if cell_xf.quote_prefix {
            r#" quotePrefix="1""#
        } else {
            ""
        };
        let apply_alignment_str = if cell_xf.apply_alignment {
            r#" applyAlignment="1""#
        } else {
            ""
        };
        let apply_font_str = if cell_xf.apply_font {
            r#" applyFont="1""#
        } else {
            ""
        };
        let apply_fill_str = if cell_xf.apply_fill {
            r#" applyFill="1""#
        } else {
            ""
        };
        let apply_number_format_str = if cell_xf.apply_number_format {
            r#" applyNumberFormat="1""#
        } else {
            ""
        };
        let apply_border_str = if cell_xf.apply_border {
            r#" applyBorder="1""#
        } else {
            ""
        };
        let properties = format!(
            "xfId=\"{xf_id}\" \
                borderId=\"{border_id}\" \
                fillId=\"{fill_id}\" \
                fontId=\"{font_id}\" \
                numFmtId=\"{num_fmt_id}\"\
                {quote_prefix_str}\
                {apply_alignment_str}\
                {apply_font_str}\
                {apply_fill_str}\
                {apply_number_format_str}\
                {apply_border_str}"
        );
        if let Some(alignment) = &cell_xf.alignment {
            let alignment = get_alignment(alignment);
            cell_xfs_str.push(format!("<xf {properties}>{alignment}</xf>"));
        } else {
            cell_xfs_str.push(format!("<xf {properties}/>"));
        }
    }
    let style_count = cell_xfs.len();
    format!(
        "<cellXfs count=\"{style_count}\">{}</cellXfs>",
        cell_xfs_str.join("")
    )
}

// <cellStyle xfId="0" name="Normal" builtinId="0"/>
// <cellStyle xfId="1" name="My custom style"/>
fn get_cell_styles_xml(styles: &Styles) -> String {
    let cell_styles = &styles.cell_styles;
    let mut cell_styles_str: Vec<String> = vec![];
    for cell_style in cell_styles {
        let xf_id = cell_style.xf_id;
        let name = &cell_style.name;
        let name = escape_xml(name);
        // Only built-in styles have a builtinId. Id 0 is "Normal", so writing it
        // for a custom style makes it a second "Normal" style.
        let builtin_id_str = match cell_style.builtin_id {
            Some(id) => format!(" builtinId=\"{id}\""),
            None => String::new(),
        };
        cell_styles_str.push(format!(
            "<cellStyle xfId=\"{xf_id}\" name=\"{name}\"{builtin_id_str}/>"
        ));
    }
    let style_count = cell_styles.len();
    format!(
        "<cellStyles count=\"{style_count}\">{}</cellStyles>",
        cell_styles_str.join("")
    )
}

pub(crate) fn get_styles_xml(model: &Workbook) -> String {
    let styles = &model.styles;
    let fonts = get_fonts_xml(styles);
    let fills = get_fills_xml(styles);
    let borders = get_borders_xml(styles);
    let number_formats = get_cell_number_formats_xml(styles);
    let cell_style_xfs = get_cell_style_xfs_xml(styles);
    let cell_xfs = get_cell_xfs_xml(styles);
    let cell_styles = get_cell_styles_xml(styles);
    let dxfs = get_dxfs_xml(styles);

    format!(
        "{XML_DECLARATION}
<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
{number_formats}\
{fonts}\
{fills}\
{borders}\
{cell_style_xfs}\
{cell_xfs}\
{cell_styles}\
{dxfs}\
</styleSheet>"
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use ironcalc_base::types::{CellStyles, Font};

    #[test]
    fn only_builtin_styles_have_a_builtin_id() {
        let cell_style = |name: &str, xf_id, builtin_id| CellStyles {
            name: name.to_string(),
            xf_id,
            builtin_id,
        };
        let styles = Styles {
            cell_styles: vec![
                cell_style("Normal", 0, Some(0)),
                cell_style("Good", 1, Some(26)),
                cell_style("My style", 2, None),
            ],
            ..Default::default()
        };
        assert_eq!(
            get_cell_styles_xml(&styles),
            "<cellStyles count=\"3\">\
             <cellStyle xfId=\"0\" name=\"Normal\" builtinId=\"0\"/>\
             <cellStyle xfId=\"1\" name=\"Good\" builtinId=\"26\"/>\
             <cellStyle xfId=\"2\" name=\"My style\"/>\
             </cellStyles>"
        );
    }

    // The schema (CT_Font) is a sequence: the children must come in this order
    // or strict readers (the Open XML SDK validator) refuse the file.
    #[test]
    fn font_children_follow_the_schema_order() {
        let styles = Styles {
            fonts: vec![Font {
                b: true,
                i: true,
                strike: true,
                u: true,
                color: Color::Rgb("#FF0000".to_string()),
                ..Default::default()
            }],
            ..Default::default()
        };
        let xml = get_fonts_xml(&styles);
        let positions: Vec<usize> = [
            "<b/>",
            "<i/>",
            "<strike/>",
            "<u/>",
            "<sz ",
            "<color ",
            "<name ",
            "<family ",
            "<scheme ",
        ]
        .iter()
        .map(|tag| xml.find(tag).unwrap())
        .collect();
        assert!(positions.is_sorted(), "{xml}");
    }
}
