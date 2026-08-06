mod context;
mod rejection;

pub(super) use context::{
    AccessFlagContext, OperandErrPosContext, TrailingTokensErrContext, UnexpectedTokenContext,
};
pub(super) use rejection::{NumericRejection, ParseNumeric};

use crate::diagnostic::{
    Diagnostic, DiagnosticLabel, DiagnosticTier, ERR_CODE_DIR_ATTR, ERR_CODE_EMPTY_FILE,
    ERR_CODE_IDENT_OF_TH_EXPECTED, ERR_CODE_INSTR_REQUIRES_EXPLICIT_TH,
    ERR_CODE_MISSING_TH_IMPLICIT_OP, ERR_CODE_MISSING_TH_OPERAND, ERR_CODE_MULTIPLE_CODE_DIR,
    ERR_CODE_MULTIPLE_INNER_CLASS, ERR_CODE_MULTIPLE_INNER_NAME, ERR_CODE_MULTIPLE_MANGLED_NAMES,
    ERR_CODE_MULTIPLE_OUTER_CLASS, ERR_CODE_MULTIPLE_PACKAGE, ERR_CODE_MULTIPLE_SUPER,
    ERR_CODE_NOT_YET_IMPL, ERR_CODE_NUMERIC_OPERAND_OVERFLOW, ERR_CODE_TH_EXPECTS_NUM,
    ERR_CODE_UNKNOWN_INSTRUCTION, IntoDiagnostic, docs_note,
};
use crate::instruction::InstructionNumericOperand;
use crate::token::type_hint::{TypeHint, TypeHintKind, TypeHintOperandName};
use crate::token::{RnsFlag, Spanned};
use crate::token::{RnsToken, Span};
use std::borrow::Cow;

// TODO: should actually take ownership when converting to Diagnostic

#[derive(Debug, PartialEq, Clone)]
pub(super) enum ParserError {
    EmptyFile(Span),
    UnexpectedToken(UnexpectedTokenContext, RnsToken),
    TrailingTokens(usize, Vec<RnsToken>, TrailingTokensErrContext),
    IdentifierOrHintExpected(Span, RnsToken, OperandErrPosContext),
    MissingTypeHintOperand {
        type_hint: Spanned<TypeHintKind>,
        operand: TypeHintOperandName,
        after_span: Span,
    },
    // TODO: the messages are total shit
    MultipleSuperDefinitions(Vec<(Span, TypeHint)>),
    MultiplePackageDefinitions(Vec<(Span, String)>),
    MultipleMangledNames(Vec<(Span, TypeHint)>),
    MultipleInnerClassRefs(Vec<(Span, TypeHint)>),
    MultipleOuterClassRefs(Vec<(Span, TypeHint)>),
    MultipleInnerNames(Vec<(Span, TypeHint)>),
    TypeHintExpectsNumericOperand {
        type_hint: Spanned<TypeHintKind>,
        rejection: NumericRejection,
    },
    InvalidAccessFlag(AccessFlagContext, Spanned<RnsFlag>),
    MissingImplicitTypeHintOperand {
        err_ctx: OperandErrPosContext,
        implicit_kind: TypeHintKind,
        operand: TypeHintOperandName,
        after_span: Span,
    },
    MultipleCodeBlocks {
        method_name: Option<TypeHint>,
        method_span: Span,
        first_code_span: Span,
        duplicate: Span,
    },
    InstructionRequiresExplicitTypeHint {
        raw_instruction: Spanned<String>,
        found: RnsToken,
    },
    UnknownInstruction(Spanned<String>),
    UnknownCodeDirectiveAttribute(RnsToken),
    // Temporary placeholder for features planned but not yet implemented.
    NotYetImplemented {
        msg: Cow<'static, str>,
        label_msg: Cow<'static, str>,
        span: Span,
    },
    InstructionOperandNumericError {
        instruction: Spanned<String>,
        rejection: NumericRejection,
        numeric_kind: InstructionNumericOperand,
    },
}

impl IntoDiagnostic for ParserError {
    // TODO: put all codes as consts somewhere, and make sure they are unique across the whole codebase
    fn code(&self) -> &'static str {
        match self {
            ParserError::TypeHintExpectsNumericOperand { .. } => ERR_CODE_TH_EXPECTS_NUM,
            ParserError::EmptyFile(_) => ERR_CODE_EMPTY_FILE,
            ParserError::UnexpectedToken(ctx, _) => ctx.error_code(),
            ParserError::IdentifierOrHintExpected(_, _, _) => ERR_CODE_IDENT_OF_TH_EXPECTED,
            ParserError::TrailingTokens(_, _, ctx) => ctx.error_code(),
            ParserError::MultipleSuperDefinitions(_) => ERR_CODE_MULTIPLE_SUPER,
            ParserError::MultiplePackageDefinitions(_) => ERR_CODE_MULTIPLE_PACKAGE,
            ParserError::MultipleMangledNames(_) => ERR_CODE_MULTIPLE_MANGLED_NAMES,
            ParserError::MultipleInnerClassRefs(_) => ERR_CODE_MULTIPLE_INNER_CLASS,
            ParserError::MultipleOuterClassRefs(_) => ERR_CODE_MULTIPLE_OUTER_CLASS,
            ParserError::MultipleInnerNames(_) => ERR_CODE_MULTIPLE_INNER_NAME,
            ParserError::MissingTypeHintOperand { .. } => ERR_CODE_MISSING_TH_OPERAND,
            ParserError::MissingImplicitTypeHintOperand { .. } => ERR_CODE_MISSING_TH_IMPLICIT_OP,
            ParserError::MultipleCodeBlocks { .. } => ERR_CODE_MULTIPLE_CODE_DIR,
            ParserError::UnknownInstruction { .. } => ERR_CODE_UNKNOWN_INSTRUCTION,
            ParserError::UnknownCodeDirectiveAttribute(_) => ERR_CODE_DIR_ATTR,
            ParserError::InstructionRequiresExplicitTypeHint { .. } => {
                ERR_CODE_INSTR_REQUIRES_EXPLICIT_TH
            }
            ParserError::InvalidAccessFlag(ctx, _) => ctx.error_code(),
            ParserError::NotYetImplemented { .. } => ERR_CODE_NOT_YET_IMPL,
            ParserError::InstructionOperandNumericError { .. } => ERR_CODE_NUMERIC_OPERAND_OVERFLOW,
        }
    }

    fn asm_msg(&self) -> Cow<'static, str> {
        match self {
            ParserError::UnknownCodeDirectiveAttribute(token) => format!(
                "'{}' is not a valid code directive attribute",
                token.token_name()
            )
            .into(),
            ParserError::UnknownInstruction(instruction) => {
                format!("invalid instruction '{}'", instruction.value).into()
            }
            ParserError::EmptyFile(_) => "file contains no class definition".into(),
            ParserError::UnexpectedToken(ctx, token) => {
                format!("unexpected {} {}", token.token_type(), ctx).into()
            }
            ParserError::IdentifierOrHintExpected(_, token, ctx) => format!(
                "unexpected {} where a {} is required",
                token.token_type(),
                ctx
            )
            .into(),
            ParserError::TrailingTokens(_, _, ctx) => {
                format!("unexpected trailing tokens after {}", ctx).into()
            }
            ParserError::MultipleSuperDefinitions(_) => "multiple .super directives".into(),
            ParserError::MultiplePackageDefinitions(_) => "multiple .package directives".into(),
            ParserError::MultipleMangledNames(_) => {
                "multiple .mangled_name directives in inner class".into()
            }
            ParserError::MultipleInnerClassRefs(_) => {
                "multiple .inner_class directives in inner_classes_attr".into()
            }
            ParserError::MultipleOuterClassRefs(_) => {
                "multiple .outer_class directives in inner_classes_attr".into()
            }
            ParserError::MultipleInnerNames(_) => {
                "multiple .inner_name directives in inner_classes_attr".into()
            }
            ParserError::TypeHintExpectsNumericOperand {
                type_hint,
                rejection,
            } => {
                let numeric_kind = type_hint.value.numeric_kind();
                let bit_width = type_hint.value.bit_width();
                let requirement = match type_hint.value {
                    TypeHintKind::CpIndex => "unsigned 16-bit integer".to_string(),
                    _ => format!("{} {}", bit_width, numeric_kind),
                };
                let article = if requirement.starts_with("unsigned") {
                    "an"
                } else {
                    "a"
                };
                match rejection {
                    NumericRejection::NotNumeric(spanned) => match type_hint.value {
                        TypeHintKind::CpIndex => format!(
                            "'{}' expects a constant pool index, but '{}' is not an integer",
                            type_hint.value.token_name(),
                            spanned.value
                        )
                        .into(),
                        _ => format!(
                            "'{}' requires {} {}, but '{}' is not a number",
                            type_hint.value.token_name(),
                            article,
                            requirement,
                            spanned.value
                        )
                        .into(),
                    },
                    NumericRejection::FloatingPoint(spanned) => format!(
                        "'{}' requires a whole number, but '{}' has a decimal point",
                        type_hint.value.token_name(),
                        spanned.value
                    )
                    .into(),
                    NumericRejection::Overflow(spanned) => format!(
                        "'{}' requires a {} {}, but '{}' is out of range",
                        type_hint.value.token_name(),
                        bit_width,
                        numeric_kind,
                        spanned.value
                    )
                    .into(),
                    NumericRejection::Missing(_) => {
                        unreachable!("Missing case handled by MissingTypeHintOperand")
                    }
                }
            }
            ParserError::MissingTypeHintOperand {
                type_hint, operand, ..
            } => format!(
                "'{}' type hint is missing its {}",
                type_hint.value.token_name(),
                operand
            )
            .into(),
            ParserError::InvalidAccessFlag(ctx, flag) => {
                format!("invalid {} access flag '{}'", ctx, flag.value.token_name()).into()
            }
            ParserError::MissingImplicitTypeHintOperand {
                err_ctx, operand, ..
            } => {
                let operand = if matches!(err_ctx, OperandErrPosContext::ImplementsName) {
                    "interface name".to_string()
                } else {
                    operand.to_string()
                };
                format!("missing {} after '{}'", operand, err_ctx.directive_name()).into()
            }
            ParserError::MultipleCodeBlocks { method_name, .. } => {
                let method = if let Some(name_hint) = method_name {
                    format!("method '{}'", name_hint.value())
                } else {
                    "method".to_string()
                };
                format!("multiple code blocks defined for {}", method).into()
            }
            ParserError::InstructionRequiresExplicitTypeHint {
                raw_instruction, ..
            } => format!(
                "instruction '{}' requires an explicit type hint",
                raw_instruction.value
            )
            .into(),
            ParserError::NotYetImplemented { msg, .. } => msg.clone(),
            ParserError::InstructionOperandNumericError {
                instruction,
                rejection,
                numeric_kind,
            } => {
                let byte_desc = numeric_kind.byte_description();
                match rejection {
                    NumericRejection::Missing(_) => format!(
                        "instruction '{}' requires a numeric operand",
                        instruction.value
                    )
                    .into(),
                    NumericRejection::NotNumeric(spanned) => format!(
                        "instruction '{}' requires a {} integer, but '{}' is not a number",
                        instruction.value, byte_desc, spanned.value
                    )
                    .into(),
                    NumericRejection::FloatingPoint(spanned) => format!(
                        "instruction '{}' requires an integer, got '{}'",
                        instruction.value, spanned.value
                    )
                    .into(),
                    NumericRejection::Overflow(spanned) => format!(
                        "instruction '{}' requires a value that fits in {}, but '{}' is out of range",
                        instruction.value, byte_desc, spanned.value
                    )
                    .into(),
                }
            }
        }
    }

    fn labels(&self) -> Vec<DiagnosticLabel> {
        match self {
            ParserError::UnknownCodeDirectiveAttribute(token) => {
                vec![DiagnosticLabel::at(
                    token.span().as_range(),
                    format!(
                        "'{}' is not a valid code directive attribute",
                        token.token_name()
                    ),
                )]
            }
            ParserError::EmptyFile(_) => {
                vec![DiagnosticLabel::at(0..0, "expected a '.class' directive")]
            }
            ParserError::UnexpectedToken(ctx, token) => match ctx {
                UnexpectedTokenContext::BeforeClassDefinition
                | UnexpectedTokenContext::AfterClassDefinition => {
                    let valid_ctx = token.can_appear_in();
                    let msg = format!(
                        "valid context{} for {} {} {}: {}.",
                        if valid_ctx.len() == 1 { "" } else { "s" },
                        token.as_identifier(),
                        token.token_type(),
                        if valid_ctx.len() == 1 { "is" } else { "are" },
                        valid_ctx
                            .iter()
                            .map(|ctx| format!("'{}'", ctx))
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                    vec![DiagnosticLabel::at(token.span().as_range(), msg)]
                }
                _ => {
                    vec![DiagnosticLabel::at(
                        token.span().as_range(),
                        "unexpected token",
                    )]
                }
            },
            ParserError::IdentifierOrHintExpected(span, token, ctx) => {
                let context_label = DiagnosticLabel::context(
                    span.as_range(),
                    format!(
                        "the '{}' directive requires a {} as operand",
                        ctx.directive_name(),
                        ctx
                    ),
                );
                let error_label = if token.is_line_terminator() {
                    DiagnosticLabel::at(span.byte_end..span.byte_end, "but nothing was provided")
                } else {
                    DiagnosticLabel::at(
                        token.span().as_range(),
                        format!(
                            "{} is not a valid identifier or type hint",
                            token.token_type()
                        ),
                    )
                };
                vec![context_label, error_label]
            }
            ParserError::TrailingTokens(last_valid_end, tokens, ctx) => {
                let context = match ctx {
                    TrailingTokensErrContext::TypeHint(th) => {
                        let operands_count = th.value.operands_count();
                        DiagnosticLabel::context(
                            th.span.as_range(),
                            format!(
                                "'{}' type hint takes {} operand{}",
                                th.value.token_name(),
                                operands_count,
                                if operands_count == 1 { "" } else { "s" }
                            ),
                        )
                    }
                    _ => DiagnosticLabel::context(
                        *last_valid_end..*last_valid_end,
                        format!("expected end of {} here", ctx),
                    ),
                };
                let msg = format!(
                    "but found {} trailing token{}",
                    tokens.len(),
                    if tokens.len() == 1 { "" } else { "s" }
                );
                let last_byte_end = tokens[tokens.len() - 1].span().byte_end;
                vec![
                    context,
                    DiagnosticLabel::at(tokens[0].span().byte_start..last_byte_end, msg),
                ]
            }
            ParserError::MultipleSuperDefinitions(defs) => {
                let mut labels = Vec::with_capacity(defs.len());
                labels.push(DiagnosticLabel::context(
                    defs[0].0.as_range(),
                    format!(
                        "first .super directive defined here with super class '{}'",
                        defs[0].1.value()
                    ),
                ));

                for (span, hint) in defs.iter().skip(1) {
                    labels.push(DiagnosticLabel::at(
                        span.as_range(),
                        format!(
                            "but another .super directive defined here with super class '{}'",
                            hint.value()
                        ),
                    ));
                }
                labels
            }
            ParserError::MultiplePackageDefinitions(defs) => {
                let mut labels = Vec::with_capacity(defs.len());
                labels.push(DiagnosticLabel::context(
                    defs[0].0.as_range(),
                    format!(
                        "first .package directive defined here with package '{}'",
                        defs[0].1
                    ),
                ));

                for (span, name) in defs.iter().skip(1) {
                    labels.push(DiagnosticLabel::at(
                        span.as_range(),
                        format!(
                            "but another .package directive defined here with package '{}'",
                            name
                        ),
                    ));
                }
                labels
            }
            ParserError::MultipleMangledNames(defs) => {
                let mut labels = Vec::with_capacity(defs.len());
                labels.push(DiagnosticLabel::context(
                    defs[0].0.as_range(),
                    format!(
                        "first .mangled_name directive defined here with name '{}'",
                        defs[0].1.value()
                    ),
                ));

                for (span, hint) in defs.iter().skip(1) {
                    labels.push(DiagnosticLabel::at(
                        span.as_range(),
                        format!(
                            "but another .mangled_name directive defined here with name '{}'",
                            hint.value()
                        ),
                    ));
                }
                labels
            }
            ParserError::MultipleInnerClassRefs(defs) => {
                let mut labels = Vec::with_capacity(defs.len());
                labels.push(DiagnosticLabel::context(
                    defs[0].0.as_range(),
                    format!(
                        "first .inner_class directive defined here with class '{}'",
                        defs[0].1.value()
                    ),
                ));

                for (span, hint) in defs.iter().skip(1) {
                    labels.push(DiagnosticLabel::at(
                        span.as_range(),
                        format!(
                            "but another .inner_class directive defined here with class '{}'",
                            hint.value()
                        ),
                    ));
                }
                labels
            }
            ParserError::MultipleOuterClassRefs(defs) => {
                let mut labels = Vec::with_capacity(defs.len());
                labels.push(DiagnosticLabel::context(
                    defs[0].0.as_range(),
                    format!(
                        "first .outer_class directive defined here with class '{}'",
                        defs[0].1.value()
                    ),
                ));

                for (span, hint) in defs.iter().skip(1) {
                    labels.push(DiagnosticLabel::at(
                        span.as_range(),
                        format!(
                            "but another .outer_class directive defined here with class '{}'",
                            hint.value()
                        ),
                    ));
                }
                labels
            }
            ParserError::MultipleInnerNames(defs) => {
                let mut labels = Vec::with_capacity(defs.len());
                labels.push(DiagnosticLabel::context(
                    defs[0].0.as_range(),
                    format!(
                        "first .inner_name directive defined here with name '{}'",
                        defs[0].1.value()
                    ),
                ));

                for (span, hint) in defs.iter().skip(1) {
                    labels.push(DiagnosticLabel::at(
                        span.as_range(),
                        format!(
                            "but another .inner_name directive defined here with name '{}'",
                            hint.value()
                        ),
                    ));
                }
                labels
            }
            ParserError::TypeHintExpectsNumericOperand {
                type_hint,
                rejection,
            } => {
                let context_label = DiagnosticLabel::context(
                    type_hint.span.as_range(),
                    type_hint.value.context_label(),
                );
                let error_label = match rejection {
                    NumericRejection::NotNumeric(spanned) => DiagnosticLabel::at(
                        spanned.span.as_range(),
                        match type_hint.value {
                            TypeHintKind::CpIndex => {
                                format!("but '{}' is not an integer", spanned.value)
                            }
                            _ => format!("but '{}' is not a number", spanned.value),
                        },
                    ),
                    NumericRejection::FloatingPoint(spanned) => DiagnosticLabel::at(
                        spanned.span.as_range(),
                        format!(
                            "but '{}' must be a whole number without a decimal point",
                            spanned.value
                        ),
                    ),
                    NumericRejection::Overflow(spanned) => DiagnosticLabel::at(
                        spanned.span.as_range(),
                        match type_hint.value {
                            TypeHintKind::CpIndex => {
                                format!("but '{}' is out of range", spanned.value)
                            }
                            _ => format!("but '{}' is out of range", spanned.value),
                        },
                    ),
                    NumericRejection::Missing(_) => {
                        unreachable!("Missing case handled by MissingTypeHintOperand")
                    }
                };
                vec![context_label, error_label]
            }
            ParserError::MissingTypeHintOperand {
                type_hint,
                operand,
                after_span,
            } => {
                vec![
                    DiagnosticLabel::context(
                        type_hint.span.as_range(),
                        type_hint.value.context_label(),
                    ),
                    DiagnosticLabel::at(
                        after_span.byte_end..after_span.byte_end,
                        format!("but {} is missing", operand),
                    ),
                ]
            }
            ParserError::MissingImplicitTypeHintOperand {
                err_ctx,
                operand,
                after_span,
                ..
            } => {
                let article = if matches!(err_ctx, OperandErrPosContext::ImplementsName) {
                    "an"
                } else {
                    "a"
                };
                let operand = if matches!(err_ctx, OperandErrPosContext::ImplementsName) {
                    "interface name".to_string()
                } else {
                    operand.to_string()
                };
                vec![
                    DiagnosticLabel::context(
                        after_span.as_range(),
                        format!(
                            "the '{}' directive requires {} {} as operand",
                            err_ctx.directive_name(),
                            article,
                            err_ctx,
                        ),
                    ),
                    DiagnosticLabel::at(
                        after_span.byte_end..after_span.byte_end,
                        format!("but {} is missing", operand),
                    ),
                ]
            }
            ParserError::InvalidAccessFlag(ctx, flag) => {
                vec![DiagnosticLabel::at(
                    flag.span.as_range(),
                    format!(
                        "'{}' is not a valid {} access flag",
                        flag.value.token_name(),
                        ctx
                    ),
                )]
            }
            ParserError::MultipleCodeBlocks {
                method_span,
                first_code_span,
                duplicate,
                method_name,
            } => {
                let method = if let Some(name_hint) = method_name {
                    format!("method '{}'", name_hint.value())
                } else {
                    "method".to_string()
                };
                vec![
                    DiagnosticLabel::context(
                        method_span.as_range(),
                        format!("{} defined here has multiple code blocks", method),
                    ),
                    DiagnosticLabel::context(
                        first_code_span.as_range(),
                        "first code block defined here",
                    ),
                    DiagnosticLabel::at(
                        duplicate.as_range(),
                        "but another code block defined here",
                    ),
                ]
            }
            ParserError::UnknownInstruction(instruction) => {
                vec![DiagnosticLabel::at(
                    instruction.span.as_range(),
                    format!("'{}' is not a valid instruction", instruction.value),
                )]
            }
            ParserError::InstructionRequiresExplicitTypeHint {
                raw_instruction,
                found,
            } => {
                let (span, message) = if matches!(found, RnsToken::Newline(_) | RnsToken::Eof(_)) {
                    (
                        raw_instruction.span.byte_end..raw_instruction.span.byte_end,
                        "but found end of line".to_string(),
                    )
                } else {
                    (
                        found.span().as_range(),
                        format!("but found {}", found.token_type()),
                    )
                };
                vec![
                    DiagnosticLabel::context(
                        raw_instruction.span.as_range(),
                        format!(
                            "the instruction '{}' requires an explicit type hint as operand",
                            raw_instruction.value
                        ),
                    ),
                    DiagnosticLabel::at(span, message),
                ]
            }
            ParserError::NotYetImplemented {
                label_msg, span, ..
            } => {
                vec![DiagnosticLabel::at(span.as_range(), label_msg.clone())]
            }
            ParserError::InstructionOperandNumericError {
                instruction,
                rejection,
                numeric_kind,
            } => {
                let byte_desc = numeric_kind.byte_description();
                let context_label = DiagnosticLabel::context(
                    instruction.span.as_range(),
                    format!(
                        "the instruction '{}' requires a {} integer as operand",
                        instruction.value, byte_desc
                    ),
                );
                let error_label = match rejection {
                    NumericRejection::Missing(_) => DiagnosticLabel::at(
                        instruction.span.byte_end..instruction.span.byte_end,
                        "but no operand was provided",
                    ),
                    NumericRejection::NotNumeric(spanned) => DiagnosticLabel::at(
                        spanned.span.as_range(),
                        format!("but '{}' is not a number", spanned.value),
                    ),
                    NumericRejection::FloatingPoint(spanned) => DiagnosticLabel::at(
                        spanned.span.as_range(),
                        format!("but '{}' is a floating-point number", spanned.value),
                    ),
                    NumericRejection::Overflow(spanned) => DiagnosticLabel::at(
                        spanned.span.as_range(),
                        format!("but '{}' is out of range", spanned.value),
                    ),
                };
                vec![context_label, error_label]
            }
        }
    }

    fn note(&self) -> Option<Cow<'static, str>> {
        Some(docs_note(self.code()))
    }

    fn help(&self) -> Option<Cow<'static, str>> {
        match self {
            ParserError::UnknownCodeDirectiveAttribute(_) => None,
            ParserError::EmptyFile(_) => {
                Some("Make sure the file contains a valid class definition.".into())
            }
            ParserError::UnexpectedToken(ctx, _) => match ctx {
                UnexpectedTokenContext::BeforeClassDefinition
                | UnexpectedTokenContext::AfterClassDefinition => {
                    Some("Ensure all code is declared inside a '.class' directive.".into())
                }
                _ => Some(
                    format!(
                        "Check the syntax of the {} and ensure all tokens are valid.",
                        ctx
                    )
                    .into(),
                ),
            }
            ParserError::IdentifierOrHintExpected(_, _token, ctx) => Some(
                format!(
                    "Provide a {} after the '{}' directive, e.g.:\n\
                     {} com.example",
                    ctx,
                    ctx.directive_name(),
                    ctx.directive_name()
                )
                .into(),
            ),
            ParserError::TrailingTokens(_, tokens, _) => {
                if tokens[0].is_directive() {
                    Some(
                        format!(
                            "If you are trying to declare a new '{}' directive, try to put it on a new line.",
                            tokens[0].token_name()
                        )
                        .into(),
                    )
                } else {
                    Some(
                        "Remove the trailing tokens or move them to a valid context.".into(),
                    )
                }
            }
            ParserError::MultipleSuperDefinitions(_) => Some(
                "A class can only have one .super directive. Remove the duplicates.".into(),
            ),
            ParserError::MultiplePackageDefinitions(_) => Some(
                "A class can only have one .package directive. Remove the duplicates.".into(),
            ),
            ParserError::MultipleMangledNames(_) => Some(
                "An inner class can only have one .mangled_name directive. Remove the duplicates."
                    .into(),
            ),
            ParserError::MultipleInnerClassRefs(_) => Some(
                "An inner_classes_attr block can only have one .inner_class directive. Remove the duplicates."
                    .into(),
            ),
            ParserError::MultipleOuterClassRefs(_) => Some(
                "An inner_classes_attr block can only have one .outer_class directive. Remove the duplicates."
                    .into(),
            ),
            ParserError::MultipleInnerNames(_) => Some(
                "An inner_classes_attr block can only have one .inner_name directive. Remove the duplicates."
                    .into(),
            ),
            ParserError::TypeHintExpectsNumericOperand {
                type_hint,
                rejection,
            } => {
                let operand_name = type_hint.value.operand_names()[0];
                let syntax = format!(
                    "{} {}",
                    type_hint.value.token_name(),
                    operand_name.placeholder()
                );
                let example = type_hint.value.example();
                let numeric_kind = type_hint.value.numeric_kind();
                let literal_kind = match type_hint.value {
                    TypeHintKind::CpIndex => "unsigned 16-bit integer",
                    _ => numeric_kind,
                };
                match rejection {
                    NumericRejection::NotNumeric(spanned) => Some(match type_hint.value {
                        TypeHintKind::CpIndex => format!(
                            "Use a decimal constant pool index here, for example:\n\
                             {}",
                            example
                        )
                        .into(),
                        _ => format!(
                            "'{}' is not a valid {} literal.\n\n\
                             Syntax:\n\
                             {}\n\n\
                             For example:\n\
                             {}",
                            spanned.value, literal_kind, syntax, example
                        )
                        .into(),
                    }),
                    NumericRejection::FloatingPoint(spanned) => {
                        let float_hint = match type_hint.value {
                            TypeHintKind::Long => "@double",
                            _ => "@float",
                        };
                        Some(
                            format!(
                                "If you need a fractional value, use {} instead:\n\
                                 {} {}",
                                float_hint, float_hint, spanned.value
                            )
                            .into(),
                        )
                    }
                    NumericRejection::Overflow(spanned) => match type_hint.value {
                        TypeHintKind::Long | TypeHintKind::Double => Some(
                            format!(
                                "The value '{}' exceeds the {}.",
                                spanned.value,
                                type_hint.value.range_description(),
                            )
                            .into(),
                        ),
                        TypeHintKind::Integer => Some(
                            format!(
                                "If you need a larger integer, use @long instead:\n\
                                 @long {}",
                                spanned.value
                            )
                            .into(),
                        ),
                        TypeHintKind::Float => Some(
                            format!(
                                "If you need a larger float, use @double instead:\n\
                                 @double {}",
                                spanned.value
                            )
                            .into(),
                        ),
                        TypeHintKind::CpIndex => Some(
                            format!(
                                "Use a constant pool index in the range 0 to {}.\n\n\
                                 Syntax:\n\
                                 {}\n\n\
                                 For example:\n\
                                 {}",
                                u16::MAX,
                                syntax,
                                example,
                            )
                            .into(),
                        ),
                        _ => unreachable!("Overflow on non-numeric type hint"),
                    },
                    NumericRejection::Missing(_) => {
                        unreachable!("Missing case handled by MissingTypeHintOperand")
                    }
                }
            }
            ParserError::MissingTypeHintOperand { type_hint, .. } => {
                let syntax = type_hint
                    .value
                    .operand_names()
                    .iter()
                    .map(|op| op.placeholder())
                    .collect::<Vec<_>>()
                    .join(" ");
                Some(
                    format!(
                        "Provide the value immediately after the hint:\n\
                         {} {}\n\n\
                         For example:\n\
                         {}",
                        type_hint.value.token_name(),
                        syntax,
                        type_hint.value.example()
                    )
                    .into(),
                )
            }
            ParserError::InvalidAccessFlag(_, _) => None,
            ParserError::MissingImplicitTypeHintOperand {
                err_ctx,
                implicit_kind,
                ..
            } => {
                let syntax = if matches!(err_ctx, OperandErrPosContext::ImplementsName) {
                    "<interface_name>".to_string()
                } else {
                    implicit_kind
                        .operand_names()
                        .iter()
                        .map(|op| op.placeholder())
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                let (location, example) = match err_ctx {
                    OperandErrPosContext::MethodDescriptor => {
                        ("after the method name".to_string(), ".method main ()V".to_string())
                    }
                    OperandErrPosContext::MethodName => {
                        ("after the '.method' directive".to_string(), ".method main ()V".to_string())
                    }
                    _ => (
                        format!("after the '{}' directive", err_ctx.directive_name()),
                        format!("{} {}", err_ctx.directive_name(), syntax),
                    ),
                };
                let article = if matches!(err_ctx, OperandErrPosContext::ImplementsName) {
                    "an"
                } else {
                    "a"
                };
                Some(
                    format!(
                        "Provide {} {} {}, e.g.:\n\
                         {}",
                        article,
                         err_ctx, location, example,
                    )
                    .into(),
                )
            }
            ParserError::MultipleCodeBlocks { .. } => {
                Some("Each method can only have one code block. Remove the duplicates or merge them into one.".into())
            }
            ParserError::UnknownInstruction { .. } => None,
            ParserError::InstructionRequiresExplicitTypeHint {raw_instruction, ..} => Some(
                format!("Please add an explicit type to the operand, for example:\n{} @string \"Hello World!\"", raw_instruction.value).into(),
            ),
            ParserError::NotYetImplemented { .. } => Some(
                "Auto-calculation of stack/locals is planned but not yet implemented. For now, specify them explicitly: .code stack N locals M".into(),
            ),
            ParserError::InstructionOperandNumericError {
                instruction,
                rejection,
                numeric_kind,
            } => {
                let min = numeric_kind.min_value();
                let max = numeric_kind.max_value();
                match rejection {
                    NumericRejection::Missing(_) => Some(
                        format!(
                            "Provide a numeric operand for the instruction '{}', e.g.:\n\
                             {} 42",
                            instruction.value, instruction.value
                        )
                        .into(),
                    ),
                    NumericRejection::NotNumeric(spanned) => Some(
                        format!(
                            "'{}' is not a valid integer.\n\n\
                             Use a decimal number in the range {} to {}.",
                            spanned.value, min, max
                        )
                        .into(),
                    ),
                    NumericRejection::FloatingPoint(_) => Some(
                        format!(
                            "Use a whole number in the range {} to {}.",
                            min, max
                        )
                        .into(),
                    ),
                    NumericRejection::Overflow(spanned) => Some(
                        format!(
                            "The value '{}' is out of range.\n\n\
                             Use a value between {} and {}.",
                            spanned.value, min, max
                        )
                        .into(),
                    ),
                }
            }
        }
    }

    fn primary_location(&self) -> Span {
        match self {
            ParserError::EmptyFile(span) | ParserError::IdentifierOrHintExpected(span, _, _) => {
                *span
            }
            ParserError::MultipleSuperDefinitions(defs) => defs[1].0,
            ParserError::MultiplePackageDefinitions(defs) => defs[1].0,
            ParserError::MultipleMangledNames(defs) => defs[1].0,
            ParserError::MultipleInnerClassRefs(defs) => defs[1].0,
            ParserError::MultipleOuterClassRefs(defs) => defs[1].0,
            ParserError::MultipleInnerNames(defs) => defs[1].0,
            ParserError::TrailingTokens(_, tokens, _) => tokens[0].span(),
            ParserError::MultipleCodeBlocks { duplicate, .. } => *duplicate,
            ParserError::UnexpectedToken(_, token)
            | ParserError::UnknownCodeDirectiveAttribute(token) => token.span(),
            ParserError::MissingTypeHintOperand { type_hint, .. }
            | ParserError::TypeHintExpectsNumericOperand { type_hint, .. } => type_hint.span,
            ParserError::InvalidAccessFlag(_, flag) => flag.span,
            ParserError::MissingImplicitTypeHintOperand { after_span, .. } => *after_span,
            ParserError::UnknownInstruction(instruction) => instruction.span,
            ParserError::InstructionRequiresExplicitTypeHint { found, .. } => found.span(),
            ParserError::NotYetImplemented { span, .. } => *span,
            ParserError::InstructionOperandNumericError {
                rejection,
                instruction,
                ..
            } => match rejection {
                NumericRejection::Missing(_) => instruction.span,
                NumericRejection::NotNumeric(spanned)
                | NumericRejection::FloatingPoint(spanned)
                | NumericRejection::Overflow(spanned) => spanned.span,
            },
        }
    }

    fn tier(&self) -> DiagnosticTier {
        DiagnosticTier::SyntaxError
    }
}

impl From<ParserError> for Vec<Diagnostic> {
    fn from(value: ParserError) -> Self {
        vec![Diagnostic::from(value)]
    }
}

impl From<ParserError> for Box<Diagnostic> {
    fn from(e: ParserError) -> Self {
        Box::new(Diagnostic::from(e))
    }
}

impl From<Box<ParserError>> for Box<Diagnostic> {
    fn from(e: Box<ParserError>) -> Self {
        Box::new(Diagnostic::from(*e))
    }
}
