use crate::disassembler::DisasmResult;
use crate::disassembler::constant_pool::{fmt_cp_entry_rns, fmt_cp_entry_with_expected_kind_rns};
use crate::disassembler::flags::fmt_class_flags_rns;
use crate::disassembler::indent_write::Indented;
use crate::disassembler::method::fmt_method_rns;
use crate::token::{DIRECTIVE_DOT_CLASS_END, DIRECTIVE_DOT_IMPLEMENTS, DIRECTIVE_DOT_SUPER};
use lvm_class::ClassFile;
use lvm_class::constant_pool::ConstantKind;
use std::fmt::Write as _;

fn fmt_signature(class: &ClassFile, ind: &mut Indented) -> DisasmResult<()> {
    fmt_class_flags_rns(&class.access_flags, ind)?;
    fmt_cp_entry_rns(ind, &class.cp, class.this_class)?;
    writeln!(ind)?;
    Ok(())
}

fn fmt_super_class(class: &ClassFile, ind: &mut Indented) -> DisasmResult<()> {
    if class.super_class == 0 {
        return Ok(());
    }

    write!(ind, "{} ", DIRECTIVE_DOT_SUPER)?;
    fmt_cp_entry_rns(ind, &class.cp, class.super_class)?;
    writeln!(ind)?;
    Ok(())
}

fn fmt_interfaces(class: &ClassFile, ind: &mut Indented) -> DisasmResult<()> {
    if !class.interfaces.is_empty() {
        writeln!(ind)?;
    }

    for interface in &class.interfaces {
        write!(ind, "{} ", DIRECTIVE_DOT_IMPLEMENTS)?;
        fmt_cp_entry_with_expected_kind_rns(ind, &class.cp, *interface, ConstantKind::Class)?;
        writeln!(ind)?;
    }

    Ok(())
}

pub(crate) fn fmt_rns(class: &ClassFile) -> DisasmResult<String> {
    let mut out = String::new();
    let mut ind = Indented::new(&mut out);
    fmt_signature(class, &mut ind)?;
    fmt_super_class(class, &mut ind)?;
    fmt_interfaces(class, &mut ind)?;

    writeln!(ind)?;

    for (i, method) in class.methods.iter().enumerate() {
        fmt_method_rns(method, &mut ind, &class.cp)?;
        if i + 1 < class.methods.len() {
            writeln!(ind)?;
        }
    }

    writeln!(ind, "{}", DIRECTIVE_DOT_CLASS_END)?;
    Ok(out)
}
