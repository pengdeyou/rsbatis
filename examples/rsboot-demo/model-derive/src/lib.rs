//! `#[derive(Model)]`：实体只声明一次字段，元数据从类型本身推导。
//!
//! 生成内容与原先手写的 `impl_model!` 完全等价：
//!
//! - `impl Default`：字段可用 `#[model(default = 表达式)]` 覆盖，其余走 `Default::default()`；
//! - `impl Model`：`apply / filter_expr / like_expr / sort_expr / active / touch_*`；
//! - 搜索、排序、唯一键、状态列、软删除都从字段名和 `#[model(...)]` 推出，不再重复书写。
//!
//! 生成的代码全部指向 `crate::common::model` 与 `crate::common::BizError`，
//! 因此只能在 rsboot-demo 里使用。

use proc_macro::TokenStream;
use quote::quote;
use syn::meta::ParseNestedMeta;
use syn::{
    parse_macro_input, Attribute, Data, DeriveInput, Expr, Fields, Ident, LitStr, Path, Type,
};

#[proc_macro_derive(Model, attributes(model))]
pub fn derive_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

struct Config {
    name: String,
    vo: Option<Path>,
    search: Vec<Ident>,
    order: Vec<Ident>,
    unique: Vec<Ident>,
    status: Option<Ident>,
}

struct FieldInfo {
    ident: Ident,
    ty: Type,
    inner: Type,
    json: String,
    filter: String,
    default: Option<Expr>,
}

fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let ident = input.ident;
    let Data::Struct(data) = input.data else {
        return Err(syn::Error::new(
            ident.span(),
            "Model 只能派生在具名字段的 struct 上",
        ));
    };
    let Fields::Named(named) = data.fields else {
        return Err(syn::Error::new(
            ident.span(),
            "Model 只能派生在具名字段的 struct 上",
        ));
    };

    let mut cfg = Config {
        name: ident.to_string(),
        vo: None,
        search: Vec::new(),
        order: vec![Ident::new("id", ident.span())],
        unique: Vec::new(),
        status: None,
    };
    if let Some(attr) = find_attr(&input.attrs, "model") {
        parse_config(attr, &mut cfg)?;
    }

    let mut fields = Vec::new();
    for field in named.named {
        let fid = field.ident.expect("具名字段");
        let ty = field.ty;
        let mut json = fid.to_string();
        let mut filter = None;
        let mut default = None;
        if let Some(attr) = find_attr(&field.attrs, "model") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("json") {
                    json = meta.value()?.parse::<LitStr>()?.value();
                    Ok(())
                } else if meta.path.is_ident("filter") {
                    filter = Some(meta.value()?.parse::<LitStr>()?.value());
                    Ok(())
                } else if meta.path.is_ident("default") {
                    default = Some(meta.value()?.parse::<Expr>()?);
                    Ok(())
                } else {
                    Err(meta.error("字段级 `model` 只支持 `json` / `filter` / `default`"))
                }
            })?;
        }
        let filter = filter.unwrap_or_else(|| json.clone());
        fields.push(FieldInfo {
            inner: inner_type(&ty),
            ident: fid,
            ty,
            json,
            filter,
            default,
        });
    }

    let vo = cfg
        .vo
        .as_ref()
        .ok_or_else(|| syn::Error::new(ident.span(), "缺少 `vo = ...`：Model 需要出参类型"))?;

    let metas = fields
        .iter()
        .filter(|f| f.ident != "id")
        .collect::<Vec<_>>();
    let json_of = |name: &Ident| -> syn::Result<LitStr> {
        fields
            .iter()
            .find(|f| &f.ident == name)
            .map(|f| LitStr::new(&f.json, name.span()))
            .ok_or_else(|| syn::Error::new(name.span(), format!("`{name}` 不是实体字段")))
    };

    let search = cfg
        .search
        .iter()
        .map(json_of)
        .collect::<syn::Result<Vec<_>>>()?;
    let order = cfg
        .order
        .iter()
        .map(json_of)
        .collect::<syn::Result<Vec<_>>>()?;
    let unique = cfg
        .unique
        .iter()
        .map(json_of)
        .collect::<syn::Result<Vec<_>>>()?;
    let status = cfg.status.as_ref().map(json_of).transpose()?;
    let status_col = match &status {
        Some(s) => quote!(Some(#s)),
        None => quote!(None),
    };

    let name_lit = LitStr::new(&cfg.name, ident.span());
    let ids = fields.iter().map(|f| &f.ident);
    let defaults = fields.iter().map(|f| match &f.default {
        Some(expr) => quote!(#expr),
        None => quote!(::core::default::Default::default()),
    });

    let applies = metas.iter().map(|f| {
        let (fid, ty, json) = (&f.ident, &f.ty, LitStr::new(&f.json, f.ident.span()));
        quote! {
            if let Some(value) = patch.get(#json) {
                if !value.is_null() {
                    self.#fid = ::serde_json::from_value::<#ty>(value.clone())
                        .map_err(|e| crate::common::BizError::field(#json, e))?;
                }
            }
        }
    });

    let filters = metas.iter().map(|f| {
        let (fid, inner, key) = (&f.ident, &f.inner, LitStr::new(&f.filter, f.ident.span()));
        quote! {
            #key => Some(
                crate::common::parse_value::<#inner>(raw)
                    .map(|v| <#ident>::#fid().eq(v)),
            ),
        }
    });
    let likes = metas.iter().map(|f| {
        let (fid, key) = (&f.ident, LitStr::new(&f.filter, f.ident.span()));
        quote!(#key => Some(<#ident>::#fid().like(pattern.to_string())),)
    });
    let sorts = metas.iter().map(|f| {
        let (fid, key) = (&f.ident, LitStr::new(&f.filter, f.ident.span()));
        quote!(#key => Some(<#ident>::#fid().expr()),)
    });

    let has_deleted_at = fields.iter().any(|f| f.ident == "deleted_at");
    let has_is_deleted = fields.iter().any(|f| f.ident == "is_deleted");
    let mut active = Vec::new();
    if has_is_deleted {
        active.push(quote!(<#ident>::is_deleted().eq(0i32)));
    }
    if has_deleted_at {
        active.push(quote!(<#ident>::deleted_at().is_null()));
    }

    let has_created = fields.iter().any(|f| f.ident == "created_at");
    let has_updated = fields.iter().any(|f| f.ident == "updated_at");
    let touch_create = if has_created {
        quote! {
            if self.created_at.is_none() {
                self.created_at = Some(now);
            }
        }
    } else {
        quote!()
    };
    let touch_create_updated = if has_updated {
        quote! {
            if self.updated_at.is_none() {
                self.updated_at = Some(now);
            }
        }
    } else {
        quote!()
    };
    let touch_update = if has_updated {
        quote!(self.updated_at = Some(now);)
    } else {
        quote!(let _ = now;)
    };

    Ok(quote! {
        impl ::core::default::Default for #ident {
            fn default() -> Self {
                Self { #(#ids: #defaults),* }
            }
        }

        impl crate::common::Model for #ident {
            type Vo = #vo;

            const NAME: &'static str = #name_lit;
            const SEARCH: &'static [&'static str] = &[#(#search),*];
            const ORDER: &'static [&'static str] = &[#(#order),*];
            const UNIQUE: &'static [&'static str] = &[#(#unique),*];
            const HAS_IS_DELETED: bool = #has_is_deleted;
            const HAS_DELETED_AT: bool = #has_deleted_at;
            const STATUS_COL: Option<&'static str> = #status_col;

            fn id(&self) -> i64 {
                self.id
            }

            fn set_id(&mut self, id: i64) {
                self.id = id;
            }

            fn id_eq(id: i64) -> ::rsbatis::Expr {
                <#ident>::id().eq(id)
            }

            fn id_ne(id: i64) -> ::rsbatis::Expr {
                <#ident>::id().ne(id)
            }

            fn active() -> Vec<::rsbatis::Expr> {
                vec![#(#active),*]
            }

            fn apply(
                &mut self,
                patch: &crate::common::Patch,
            ) -> Result<(), crate::common::BizError> {
                #(#applies)*
                Ok(())
            }

            fn filter_expr(
                key: &str,
                raw: &str,
            ) -> Option<Result<::rsbatis::Expr, crate::common::BizError>> {
                match key {
                    "id" => Some(
                        crate::common::parse_value::<i64>(raw)
                            .map(|v| <#ident>::id().eq(v)),
                    ),
                    #(#filters)*
                    _ => None,
                }
            }

            fn like_expr(key: &str, pattern: &str) -> Option<::rsbatis::Expr> {
                match key {
                    #(#likes)*
                    _ => None,
                }
            }

            fn sort_expr(key: &str) -> Option<::rsbatis::Expr> {
                match key {
                    "id" => Some(<#ident>::id().expr()),
                    #(#sorts)*
                    _ => None,
                }
            }

            fn touch_create(&mut self, now: ::chrono::NaiveDateTime) {
                #touch_create
                #touch_create_updated
            }

            fn touch_update(&mut self, now: ::chrono::NaiveDateTime) {
                #touch_update
            }
        }
    })
}

fn find_attr<'a>(attrs: &'a [Attribute], name: &str) -> Option<&'a Attribute> {
    attrs.iter().find(|a| a.path().is_ident(name))
}

fn parse_config(attr: &Attribute, cfg: &mut Config) -> syn::Result<()> {
    attr.parse_nested_meta(|meta| {
        if meta.path.is_ident("name") {
            cfg.name = meta.value()?.parse::<LitStr>()?.value();
        } else if meta.path.is_ident("vo") {
            cfg.vo = Some(meta.value()?.parse::<Path>()?);
        } else if meta.path.is_ident("search") {
            cfg.search = idents_in(&meta)?;
        } else if meta.path.is_ident("order") {
            cfg.order = idents_in(&meta)?;
        } else if meta.path.is_ident("unique") {
            cfg.unique = idents_in(&meta)?;
        } else if meta.path.is_ident("status") {
            cfg.status = Some(meta.value()?.parse::<Ident>()?);
        } else {
            return Err(meta.error(
                "结构体级 `model` 支持 `name` / `vo` / `search` / `order` / `unique` / `status`",
            ));
        }
        Ok(())
    })
}

fn idents_in(meta: &ParseNestedMeta) -> syn::Result<Vec<Ident>> {
    let content;
    syn::parenthesized!(content in meta.input);
    let mut out = Vec::new();
    while !content.is_empty() {
        out.push(content.parse::<Ident>()?);
        if content.peek(syn::Token![,]) {
            content.parse::<syn::Token![,]>()?;
        }
    }
    Ok(out)
}

fn inner_type(ty: &Type) -> Type {
    let Type::Path(path) = ty else {
        return ty.clone();
    };
    let Some(seg) = path.path.segments.last() else {
        return ty.clone();
    };
    if seg.ident != "Option" {
        return ty.clone();
    }
    let syn::PathArguments::AngleBracketed(args) = &seg.arguments else {
        return ty.clone();
    };
    match args.args.first() {
        Some(syn::GenericArgument::Type(inner)) => inner.clone(),
        _ => ty.clone(),
    }
}

#[proc_macro_derive(Vo, attributes(vo))]
pub fn derive_vo(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand_vo(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand_vo(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let ident = input.ident;
    let Data::Struct(data) = input.data else {
        return Err(syn::Error::new(
            ident.span(),
            "Vo 只能派生在具名字段的 struct 上",
        ));
    };
    let Fields::Named(named) = data.fields else {
        return Err(syn::Error::new(
            ident.span(),
            "Vo 只能派生在具名字段的 struct 上",
        ));
    };
    let attr = find_attr(&input.attrs, "vo")
        .ok_or_else(|| syn::Error::new(ident.span(), "缺少 `#[vo(entity = ...)]`"))?;
    let mut entity: Option<Path> = None;
    attr.parse_nested_meta(|meta| {
        if meta.path.is_ident("entity") {
            entity = Some(meta.value()?.parse::<Path>()?);
            Ok(())
        } else {
            Err(meta.error("`vo` 只支持 `entity = ...`"))
        }
    })?;
    let entity = entity.ok_or_else(|| syn::Error::new(ident.span(), "缺少 `entity = ...`"))?;

    let fields = named.named.into_iter().map(|f| {
        let fid = f.ident.expect("具名字段");
        let copy = is_copy(&f.ty);
        let value = if copy {
            quote!(e.#fid)
        } else {
            quote!(::core::clone::Clone::clone(&e.#fid))
        };
        quote!(#fid: #value)
    });

    Ok(quote! {
        impl ::core::convert::From<&#entity> for #ident {
            fn from(e: &#entity) -> Self {
                Self { #(#fields),* }
            }
        }
    })
}

fn is_copy(ty: &Type) -> bool {
    let Type::Path(path) = ty else {
        return false;
    };
    let Some(seg) = path.path.segments.last() else {
        return false;
    };
    matches!(
        seg.ident.to_string().as_str(),
        "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "f32" | "f64" | "bool"
    )
}
