pub(crate) use crate::token::flag::RnsFlag;
pub(crate) use crate::token::kind::RnsTokenKind;
pub(crate) use crate::token::span::{Span, Spanned};
use crate::token::type_hint::TypeHintKind;
use std::fmt::{Display, Formatter};

pub mod flag;
mod kind;
pub(crate) mod span;
pub mod type_hint;

pub const DIRECTIVE_DOT_CLASS: &str = ".class";
pub const DIRECTIVE_DOT_INNER: &str = ".inner";
pub const DIRECTIVE_DOT_INNER_CLASSES_ATTR: &str = ".inner_classes_attr";
pub const DIRECTIVE_DOT_INNER_CLASSES_ATTR_END: &str = ".inner_classes_attr_end";
pub const DIRECTIVE_DOT_INNER_CLASS: &str = ".inner_class";
pub const DIRECTIVE_DOT_OUTER_CLASS: &str = ".outer_class";
pub const DIRECTIVE_DOT_FLAGS: &str = ".flags";
pub const DIRECTIVE_DOT_INNER_NAME: &str = ".inner_name";
pub const DIRECTIVE_DOT_SUPER: &str = ".super";
pub const DIRECTIVE_DOT_METHOD: &str = ".method";
pub const DIRECTIVE_DOT_PACKAGE: &str = ".package";
pub const DIRECTIVE_DOT_CLASS_END: &str = ".class_end";
pub const DIRECTIVE_DOT_INNER_END: &str = ".inner_end";
pub const DIRECTIVE_DOT_METHOD_END: &str = ".method_end";
pub const DIRECTIVE_DOT_CODE_END: &str = ".code_end";
pub const DIRECTIVE_DOT_CODE: &str = ".code";
pub const DIRECTIVE_DOT_ANNOTATION: &str = ".annotation";
pub const DIRECTIVE_DOT_MANGLED_NAME: &str = ".mangled_name";
pub const DIRECTIVE_DOT_IMPLEMENTS: &str = ".implements";

pub const DIRECTIVE_INNER: &str = "inner";
pub const DIRECTIVE_INNER_END: &str = "inner_end";
pub const DIRECTIVE_INNER_CLASSES_ATTR: &str = "inner_classes_attr";
pub const DIRECTIVE_INNER_CLASSES_ATTR_END: &str = "inner_classes_attr_end";
pub const DIRECTIVE_INNER_CLASS: &str = "inner_class";
pub const DIRECTIVE_OUTER_CLASS: &str = "outer_class";
pub const DIRECTIVE_FLAGS: &str = "flags";
pub const DIRECTIVE_INNER_NAME: &str = "inner_name";
pub const DIRECTIVE_CLASS: &str = "class";
pub const DIRECTIVE_SUPER: &str = "super";
pub const DIRECTIVE_PACKAGE: &str = "package";
pub const DIRECTIVE_METHOD: &str = "method";
pub const DIRECTIVE_CLASS_END: &str = "class_end";
pub const DIRECTIVE_METHOD_END: &str = "method_end";
pub const DIRECTIVE_CODE_END: &str = "code_end";
pub const DIRECTIVE_CODE: &str = "code";
pub const DIRECTIVE_ANNOTATION: &str = "annotation";
pub const DIRECTIVE_MANGLED_NAME: &str = "mangled_name";
pub const DIRECTIVE_IMPLEMENTS: &str = "implements";

pub const FLAG_PUBLIC: &str = "public";
pub const FLAG_STATIC: &str = "static";
pub const FLAG_FINAL: &str = "final";
pub const FLAG_SUPER: &str = "super";
pub const FLAG_INTERFACE: &str = "interface";
pub const FLAG_ABSTRACT: &str = "abstract";
pub const FLAG_ENUM: &str = "enum";
pub const FLAG_SYNTHETIC: &str = "synthetic";
pub const FLAG_ANNOTATION: &str = "annotation";
pub const FLAG_MODULE: &str = "module";
pub const FLAG_PRIVATE: &str = "private";
pub const FLAG_PROTECTED: &str = "protected";
pub const FLAG_SYNCHRONIZED: &str = "synchronized";
pub const FLAG_BRIDGE: &str = "bridge";
pub const FLAG_VARARGS: &str = "varargs";
pub const FLAG_NATIVE: &str = "native";
pub const FLAG_STRICT: &str = "strict";

pub const TOKEN_TYPE_DIRECTIVE: &str = "directive";
pub const TOKEN_TYPE_ACCESS_FLAG: &str = "access flag";
pub const TOKEN_TYPE_IDENTIFIER: &str = "identifier";
pub const TOKEN_TYPE_NEWLINE: &str = "newline";
pub const TOKEN_TYPE_EOF: &str = "eof";
pub const TOKEN_TYPE_TYPE_HINT: &str = "type hint";
pub const TOKEN_TYPE_LABEL: &str = "label";

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub enum RnsTokenContext {
    ClassDefinition,
    ClassBody,
    InnerBody,
    InnerClassesAttrBody,
    MethodDefinition,
    MethodBody,
    CodeBody,
    Operand,
    TopLevel,
    Contextless,
}

// TODO: for all strings I can use str instead of String or just a span
#[derive(Debug, Eq, PartialEq, Clone)]
pub enum RnsToken {
    // directives
    DotClass(Span),
    DotClassEnd(Span),
    DotInner(Span),
    DotInnerEnd(Span),
    DotInnerClassesAttr(Span),
    DotInnerClassesAttrEnd(Span),
    DotInnerClass(Span),
    DotOuterClass(Span),
    DotFlags(Span),
    DotInnerName(Span),
    DotSuper(Span),
    DotMethod(Span),
    DotMethodEnd(Span),
    DotCode(Span),
    DotCodeEnd(Span),
    DotImplements(Span),
    DotAnnotation(Span),
    DotPackage(Span),
    DotMangledName(Span),

    Label(Spanned<String>),
    AccessFlag(Spanned<RnsFlag>),
    TypeHint(Spanned<TypeHintKind>),

    Identifier(Spanned<String>),
    Newline(Span),
    Eof(Span),
}

impl Display for RnsTokenContext {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            RnsTokenContext::ClassDefinition => write!(f, "class definition"),
            RnsTokenContext::ClassBody => write!(f, "class body"),
            RnsTokenContext::InnerBody => write!(f, "inner body"),
            RnsTokenContext::InnerClassesAttrBody => write!(f, "inner_classes_attr body"),
            RnsTokenContext::MethodDefinition => write!(f, "method definition"),
            RnsTokenContext::MethodBody => write!(f, "method body"),
            RnsTokenContext::CodeBody => write!(f, "code body"),
            RnsTokenContext::Operand => write!(f, "operand"),
            RnsTokenContext::TopLevel => write!(f, "file top level"),
            RnsTokenContext::Contextless => write!(f, "everywhere"),
        }
    }
}

impl RnsToken {
    pub fn token_name(&self) -> &'static str {
        match self {
            RnsToken::DotInner(_) => DIRECTIVE_DOT_INNER,
            RnsToken::DotInnerEnd(_) => DIRECTIVE_DOT_INNER_END,
            RnsToken::DotInnerClassesAttr(_) => DIRECTIVE_DOT_INNER_CLASSES_ATTR,
            RnsToken::DotInnerClassesAttrEnd(_) => DIRECTIVE_DOT_INNER_CLASSES_ATTR_END,
            RnsToken::DotInnerClass(_) => DIRECTIVE_DOT_INNER_CLASS,
            RnsToken::DotOuterClass(_) => DIRECTIVE_DOT_OUTER_CLASS,
            RnsToken::DotFlags(_) => DIRECTIVE_DOT_FLAGS,
            RnsToken::DotInnerName(_) => DIRECTIVE_DOT_INNER_NAME,
            RnsToken::DotClass(_) => DIRECTIVE_DOT_CLASS,
            RnsToken::DotSuper(_) => DIRECTIVE_DOT_SUPER,
            RnsToken::DotMethod(_) => DIRECTIVE_DOT_METHOD,
            RnsToken::DotPackage(_) => DIRECTIVE_DOT_PACKAGE,
            RnsToken::DotClassEnd(_) => DIRECTIVE_DOT_CLASS_END,
            RnsToken::DotMethodEnd(_) => DIRECTIVE_DOT_METHOD_END,
            RnsToken::DotCodeEnd(_) => DIRECTIVE_DOT_CODE_END,
            RnsToken::DotCode(_) => DIRECTIVE_DOT_CODE,
            RnsToken::DotAnnotation(_) => DIRECTIVE_DOT_ANNOTATION,
            RnsToken::AccessFlag(spanned) => spanned.value.token_name(),
            RnsToken::TypeHint(spanned) => spanned.value.token_name(),
            RnsToken::Identifier(_) => TOKEN_TYPE_IDENTIFIER,
            RnsToken::Label(_) => TOKEN_TYPE_LABEL,
            RnsToken::Newline(_) => TOKEN_TYPE_NEWLINE,
            RnsToken::Eof(_) => TOKEN_TYPE_EOF,
            RnsToken::DotMangledName(_) => DIRECTIVE_DOT_MANGLED_NAME,
            RnsToken::DotImplements(_) => DIRECTIVE_DOT_IMPLEMENTS,
        }
    }

    // TODO: remove? replace? don't like it..
    pub fn can_appear_in(&self) -> &[RnsTokenContext] {
        match self {
            RnsToken::DotClass(_) => &[RnsTokenContext::TopLevel],
            RnsToken::DotSuper(_)
            | RnsToken::DotMethod(_)
            | RnsToken::DotPackage(_)
            | RnsToken::DotInner(_)
            | RnsToken::DotClassEnd(_) => &[RnsTokenContext::ClassBody],
            RnsToken::DotImplements(_) => &[RnsTokenContext::ClassBody, RnsTokenContext::InnerBody],
            RnsToken::DotInnerClassesAttr(_) => {
                &[RnsTokenContext::ClassBody, RnsTokenContext::InnerBody]
            }
            RnsToken::DotInnerEnd(_) => &[RnsTokenContext::InnerBody],
            RnsToken::DotInnerClassesAttrEnd(_) => &[RnsTokenContext::InnerClassesAttrBody],
            RnsToken::DotInnerClass(_)
            | RnsToken::DotOuterClass(_)
            | RnsToken::DotFlags(_)
            | RnsToken::DotInnerName(_) => &[RnsTokenContext::InnerClassesAttrBody],
            RnsToken::DotMethodEnd(_) => &[RnsTokenContext::MethodBody],
            RnsToken::DotCodeEnd(_) => &[RnsTokenContext::CodeBody],
            RnsToken::DotCode(_) => &[RnsTokenContext::MethodBody],
            RnsToken::DotAnnotation(_) => {
                &[RnsTokenContext::ClassBody, RnsTokenContext::MethodBody]
            }
            RnsToken::AccessFlag(_) => &[
                RnsTokenContext::ClassDefinition,
                RnsTokenContext::MethodDefinition,
            ],
            RnsToken::DotMangledName(_) => &[RnsTokenContext::InnerBody],
            RnsToken::Newline(_) | RnsToken::Eof(_) => &[RnsTokenContext::Contextless],
            RnsToken::TypeHint(_) | RnsToken::Identifier(_) => &[RnsTokenContext::Operand],
            RnsToken::Label(_) => &[RnsTokenContext::CodeBody],
        }
    }

    pub fn kind(&self) -> RnsTokenKind {
        match self {
            RnsToken::DotClass(_) => RnsTokenKind::DotClass,
            RnsToken::DotSuper(_) => RnsTokenKind::DotSuper,
            RnsToken::DotMethod(_) => RnsTokenKind::DotMethod,
            RnsToken::DotClassEnd(_) => RnsTokenKind::DotClassEnd,
            RnsToken::DotInner(_) => RnsTokenKind::DotInner,
            RnsToken::DotInnerEnd(_) => RnsTokenKind::DotInnerEnd,
            RnsToken::DotInnerClassesAttr(_) => RnsTokenKind::DotInnerClassesAttr,
            RnsToken::DotInnerClassesAttrEnd(_) => RnsTokenKind::DotInnerClassesAttrEnd,
            RnsToken::DotInnerClass(_) => RnsTokenKind::DotInnerClass,
            RnsToken::DotOuterClass(_) => RnsTokenKind::DotOuterClass,
            RnsToken::DotFlags(_) => RnsTokenKind::DotFlags,
            RnsToken::DotInnerName(_) => RnsTokenKind::DotInnerName,
            RnsToken::DotMethodEnd(_) => RnsTokenKind::DotMethodEnd,
            RnsToken::DotPackage(_) => RnsTokenKind::DotPackage,
            RnsToken::DotCodeEnd(_) => RnsTokenKind::DotCodeEnd,
            RnsToken::DotCode(_) => RnsTokenKind::DotCode,
            RnsToken::DotAnnotation(_) => RnsTokenKind::DotAnnotation,
            RnsToken::DotMangledName(_) => RnsTokenKind::DotMangledName,
            RnsToken::DotImplements(_) => RnsTokenKind::DotImplements,
            RnsToken::AccessFlag(spanned) => RnsTokenKind::AccessFlag(spanned.value),
            RnsToken::TypeHint(spanned) => RnsTokenKind::TypeHint(spanned.value),
            RnsToken::Identifier(_) => RnsTokenKind::Identifier,
            RnsToken::Label(_) => RnsTokenKind::Label,
            RnsToken::Newline(_) => RnsTokenKind::Newline,
            RnsToken::Eof(_) => RnsTokenKind::Eof,
        }
    }

    pub fn is_line_terminator(&self) -> bool {
        matches!(self, RnsToken::Newline(_) | RnsToken::Eof(_))
    }

    pub fn is_directive(&self) -> bool {
        matches!(
            self,
            RnsToken::DotClass(_)
                | RnsToken::DotClassEnd(_)
                | RnsToken::DotSuper(_)
                | RnsToken::DotMethod(_)
                | RnsToken::DotMethodEnd(_)
                | RnsToken::DotCode(_)
                | RnsToken::DotCodeEnd(_)
                | RnsToken::DotAnnotation(_)
                | RnsToken::DotPackage(_)
                | RnsToken::DotInner(_)
                | RnsToken::DotInnerEnd(_)
                | RnsToken::DotInnerClassesAttr(_)
                | RnsToken::DotInnerClassesAttrEnd(_)
                | RnsToken::DotInnerClass(_)
                | RnsToken::DotOuterClass(_)
                | RnsToken::DotFlags(_)
                | RnsToken::DotInnerName(_)
                | RnsToken::DotMangledName(_)
                | RnsToken::DotImplements(_)
        )
    }

    pub fn matches_kind(&self, kind: RnsTokenKind) -> bool {
        match (self, kind) {
            (RnsToken::DotClass(_), RnsTokenKind::DotClass)
            | (RnsToken::DotClassEnd(_), RnsTokenKind::DotClassEnd)
            | (RnsToken::DotSuper(_), RnsTokenKind::DotSuper)
            | (RnsToken::DotMethod(_), RnsTokenKind::DotMethod)
            | (RnsToken::DotMethodEnd(_), RnsTokenKind::DotMethodEnd)
            | (RnsToken::DotCode(_), RnsTokenKind::DotCode)
            | (RnsToken::DotCodeEnd(_), RnsTokenKind::DotCodeEnd)
            | (RnsToken::DotAnnotation(_), RnsTokenKind::DotAnnotation)
            | (RnsToken::DotPackage(_), RnsTokenKind::DotPackage)
            | (RnsToken::DotInner(_), RnsTokenKind::DotInner)
            | (RnsToken::DotInnerEnd(_), RnsTokenKind::DotInnerEnd)
            | (RnsToken::DotInnerClassesAttr(_), RnsTokenKind::DotInnerClassesAttr)
            | (RnsToken::DotInnerClassesAttrEnd(_), RnsTokenKind::DotInnerClassesAttrEnd)
            | (RnsToken::DotInnerClass(_), RnsTokenKind::DotInnerClass)
            | (RnsToken::DotOuterClass(_), RnsTokenKind::DotOuterClass)
            | (RnsToken::DotFlags(_), RnsTokenKind::DotFlags)
            | (RnsToken::DotInnerName(_), RnsTokenKind::DotInnerName)
            | (RnsToken::DotMangledName(_), RnsTokenKind::DotMangledName)
            | (RnsToken::DotImplements(_), RnsTokenKind::DotImplements) => true,
            (RnsToken::AccessFlag(spanned), RnsTokenKind::AccessFlag(expected_flag)) => {
                spanned.value == expected_flag
            }
            (RnsToken::TypeHint(spanned), RnsTokenKind::TypeHint(expected_hint)) => {
                spanned.value == expected_hint
            }
            (RnsToken::Identifier(_), RnsTokenKind::Identifier) => true,
            (RnsToken::Label(_), RnsTokenKind::Label) => true,
            (RnsToken::Newline(_), RnsTokenKind::Newline) => true,
            (RnsToken::Eof(_), RnsTokenKind::Eof) => true,
            _ => false,
        }
    }

    pub fn is_access_flag(&self) -> bool {
        matches!(self, RnsToken::AccessFlag(_))
    }

    pub fn from_directive(name: &str, span: Span) -> Option<Self> {
        match name {
            DIRECTIVE_PACKAGE => Some(RnsToken::DotPackage(span)),
            DIRECTIVE_CLASS => Some(RnsToken::DotClass(span)),
            DIRECTIVE_SUPER => Some(RnsToken::DotSuper(span)),
            DIRECTIVE_METHOD => Some(RnsToken::DotMethod(span)),
            DIRECTIVE_CLASS_END => Some(RnsToken::DotClassEnd(span)),
            DIRECTIVE_METHOD_END => Some(RnsToken::DotMethodEnd(span)),
            DIRECTIVE_CODE_END => Some(RnsToken::DotCodeEnd(span)),
            DIRECTIVE_CODE => Some(RnsToken::DotCode(span)),
            DIRECTIVE_ANNOTATION => Some(RnsToken::DotAnnotation(span)),
            DIRECTIVE_INNER => Some(RnsToken::DotInner(span)),
            DIRECTIVE_INNER_END => Some(RnsToken::DotInnerEnd(span)),
            DIRECTIVE_INNER_CLASSES_ATTR => Some(RnsToken::DotInnerClassesAttr(span)),
            DIRECTIVE_INNER_CLASSES_ATTR_END => Some(RnsToken::DotInnerClassesAttrEnd(span)),
            DIRECTIVE_INNER_CLASS => Some(RnsToken::DotInnerClass(span)),
            DIRECTIVE_OUTER_CLASS => Some(RnsToken::DotOuterClass(span)),
            DIRECTIVE_FLAGS => Some(RnsToken::DotFlags(span)),
            DIRECTIVE_INNER_NAME => Some(RnsToken::DotInnerName(span)),
            DIRECTIVE_MANGLED_NAME => Some(RnsToken::DotMangledName(span)),
            DIRECTIVE_IMPLEMENTS => Some(RnsToken::DotImplements(span)),
            _ => None,
        }
    }

    pub fn from_identifier(mut name: String, span: Span) -> Self {
        if let Ok(access_flag) = RnsFlag::try_from(name.as_str()) {
            RnsToken::AccessFlag(Spanned::new(access_flag, span))
        } else if name.ends_with(':') && name.len() > 1 {
            name.pop(); // remove the trailing ':'
            RnsToken::Label(Spanned::new(name, span))
        } else {
            RnsToken::Identifier(Spanned::new(name, span))
        }
    }

    pub fn span(&self) -> Span {
        match self {
            RnsToken::DotClass(span)
            | RnsToken::DotClassEnd(span)
            | RnsToken::DotInner(span)
            | RnsToken::DotInnerEnd(span)
            | RnsToken::DotInnerClassesAttr(span)
            | RnsToken::DotInnerClassesAttrEnd(span)
            | RnsToken::DotInnerClass(span)
            | RnsToken::DotOuterClass(span)
            | RnsToken::DotFlags(span)
            | RnsToken::DotInnerName(span)
            | RnsToken::DotSuper(span)
            | RnsToken::DotMethod(span)
            | RnsToken::DotMethodEnd(span)
            | RnsToken::DotCode(span)
            | RnsToken::DotCodeEnd(span)
            | RnsToken::DotAnnotation(span)
            | RnsToken::DotMangledName(span)
            | RnsToken::DotImplements(span)
            | RnsToken::DotPackage(span)
            | RnsToken::Newline(span)
            | RnsToken::Eof(span) => *span,
            RnsToken::Identifier(spanned) | RnsToken::Label(spanned) => spanned.span,
            RnsToken::AccessFlag(spanned) => spanned.span,
            RnsToken::TypeHint(spanned) => spanned.span,
        }
    }

    pub fn token_type(&self) -> &'static str {
        match self {
            RnsToken::DotClass(_)
            | RnsToken::DotClassEnd(_)
            | RnsToken::DotInner(_)
            | RnsToken::DotInnerEnd(_)
            | RnsToken::DotInnerClassesAttr(_)
            | RnsToken::DotInnerClassesAttrEnd(_)
            | RnsToken::DotInnerClass(_)
            | RnsToken::DotOuterClass(_)
            | RnsToken::DotFlags(_)
            | RnsToken::DotInnerName(_)
            | RnsToken::DotSuper(_)
            | RnsToken::DotMethod(_)
            | RnsToken::DotMethodEnd(_)
            | RnsToken::DotAnnotation(_)
            | RnsToken::DotCode(_)
            | RnsToken::DotPackage(_)
            | RnsToken::DotImplements(_)
            | RnsToken::DotMangledName(_)
            | RnsToken::DotCodeEnd(_) => TOKEN_TYPE_DIRECTIVE,
            RnsToken::AccessFlag(_) => TOKEN_TYPE_ACCESS_FLAG,
            RnsToken::Identifier(_) => TOKEN_TYPE_IDENTIFIER,
            RnsToken::Label(_) => TOKEN_TYPE_LABEL,
            RnsToken::Newline(_) => TOKEN_TYPE_NEWLINE,
            RnsToken::Eof(_) => TOKEN_TYPE_EOF,
            RnsToken::TypeHint(_) => TOKEN_TYPE_TYPE_HINT,
        }
    }

    pub fn as_identifier(&self) -> &str {
        match self {
            RnsToken::Identifier(spanned) => &spanned.value,
            _ => self.token_name(),
        }
    }
}

impl Display for RnsToken {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.token_name())
    }
}
