use crate::disassembler::indent_write::Indented;
use crate::disassembler::{DisasmError, DisasmResult};
use crate::token::type_hint::{TYPE_HINT_AT_CLASS, TYPE_HINT_AT_STRING, TYPE_HINT_AT_UTF8};
use lvm_class::constant_pool::{ConstantEntry, ConstantKind, ConstantPool};
use std::fmt::Write as _;

fn get_raw_entry(cp: &ConstantPool, idx: u16) -> DisasmResult<&ConstantEntry> {
    cp.inner
        .get(idx as usize)
        .ok_or(DisasmError::ConstantNotFound(idx))
}

fn fmt_entry_kind_to_rns_th(ind: &mut Indented, kind: ConstantKind) -> DisasmResult<()> {
    let th_str = match kind {
        ConstantKind::Utf8 => TYPE_HINT_AT_UTF8,
        ConstantKind::Class => TYPE_HINT_AT_CLASS,
        ConstantKind::String => TYPE_HINT_AT_STRING,
        other => unimplemented!(
            "formatting constant pool entry kind {other:?} to RNS type hint is not implemented yet"
        ),
    };
    write!(ind, "{th_str} ")?;
    Ok(())
}

// TODO: this one should be used everywhere instead of fmt_cp_entry_rns. and find better name
pub(crate) fn fmt_cp_entry_with_expected_kind_rns(
    ind: &mut Indented,
    cp: &ConstantPool,
    idx: u16,
    cp_entry_type: ConstantKind,
) -> DisasmResult<()> {
    let entry = get_raw_entry(cp, idx)?;
    let entry_kind = entry.get_kind();
    if entry_kind != cp_entry_type {
        fmt_entry_kind_to_rns_th(ind, entry_kind)?;
    }
    fmt_entry_rns(entry, ind, cp)
}

pub(crate) fn fmt_cp_entry_rns(
    ind: &mut Indented,
    cp: &ConstantPool,
    idx: u16,
) -> DisasmResult<()> {
    let entry = get_raw_entry(cp, idx)?;
    fmt_entry_rns(entry, ind, cp)
}

pub(crate) fn fmt_entry_rns(
    entry: &ConstantEntry,
    ind: &mut Indented,
    cp: &ConstantPool,
) -> DisasmResult<()> {
    match entry {
        ConstantEntry::Utf8(s) => write!(ind, "{s}")?,
        ConstantEntry::Class(class_idx) => fmt_cp_entry_rns(ind, cp, *class_idx)?,
        ConstantEntry::NameAndType(name_and_type) => {
            fmt_cp_entry_rns(ind, cp, name_and_type.name_index)?;
            write!(ind, " ")?;
            fmt_cp_entry_rns(ind, cp, name_and_type.descriptor_index)?;
        }
        ConstantEntry::MethodRef(method_ref) => {
            fmt_cp_entry_rns(ind, cp, method_ref.class_index)?;
            write!(ind, " ")?;
            fmt_cp_entry_rns(ind, cp, method_ref.name_and_type_index)?;
        }
        ConstantEntry::FieldRef(field_ref) => {
            fmt_cp_entry_rns(ind, cp, field_ref.class_index)?;
            write!(ind, " ")?;
            fmt_cp_entry_rns(ind, cp, field_ref.name_and_type_index)?;
        }
        ConstantEntry::String(idx) => {
            write!(ind, "\"")?;
            fmt_cp_entry_rns(ind, cp, *idx)?;
            write!(ind, "\"")?;
        }
        other => return Err(DisasmError::UnsupportedConstant(format!("{other:?}"))),
    }

    Ok(())
}
