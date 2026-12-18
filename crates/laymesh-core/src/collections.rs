//! Value-based dictionaries, snapshot iteration, and palette method dispatch.
use crate::{
    Loc, Result,
    engine::{API, Engine},
    model::*,
    parser::{CompClause, Expr, Pattern},
};
use indexmap::IndexMap;
use std::rc::Rc;
impl Engine {
    pub(crate) fn key(&self, v: &V, l: Loc) -> Result<String> {
        match v.value() {
            V::Text(s, _) => Ok(s.clone()),
            _ => Err(self.error("E_TYPE", "字典键必须为字符串", l)),
        }
    }
    pub(crate) fn sequence(&self, v: V, l: Loc) -> Result<Vec<V>> {
        let items = match v {
            V::List(v) => (*v).clone(),
            V::Dict(d) => d.keys().map(V::text).collect(),
            V::Map(m) => m.keys().map(V::text).collect(),
            V::Geometry(q) => self.geometry_items(&q, l)?,
            _ => {
                return Err(self.error("E_TYPE", "需要列表、字典、数据表或几何集合", l));
            }
        };
        if items.len() > 10_000 {
            return Err(self.error("E_LIMIT", "循环次数超过 10,000", l));
        }
        Ok(items)
    }
    pub(crate) fn bind_pattern(&self, p: &Pattern, value: V, l: Loc) -> Result<Vec<(String, V)>> {
        match p {
            Pattern::Name(n) => Ok(if n == "_" {
                vec![]
            } else {
                vec![(n.clone(), value)]
            }),
            Pattern::Tuple(ps) => {
                let V::List(vs) = value else {
                    return Err(self.error("E_TYPE", "解构赋值需要列表或元组", l));
                };
                if ps.len() != vs.len() {
                    return Err(self.error("E_ARG", "解构元素数量不匹配", l));
                }
                let mut out = vec![];
                for (p, v) in ps.iter().zip(vs.iter().cloned()) {
                    out.extend(self.bind_pattern(p, v, l)?);
                }
                Ok(out)
            }
        }
    }
    fn value_args(&self, name: &str, pos: &[V], mut a: Args, l: Loc) -> Result<Args> {
        self.validate_args(name, &mut a, pos, l)?;
        a.retain(|k, _| !k.starts_with("__"));
        let api = API["api"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"] == name)
            .unwrap();
        for (key, v) in api["positional"].as_array().into_iter().flatten().zip(pos) {
            let key = key.as_str().unwrap();
            if a.insert(key.into(), v.clone()).is_some() {
                return Err(self.error("E_ARG", format!("重复参数 {key}"), l));
            }
        }
        for key in api["required"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|k| k.as_str())
        {
            if !a.contains_key(key) {
                return Err(self.error("E_ARG", format!("缺少参数 {key}"), l));
            }
        }
        Ok(a)
    }
    fn color_count(&self, a: &Args, l: Loc) -> Result<Option<usize>> {
        match a.get("n") {
            None | Some(V::Null) => Ok(None),
            Some(v) => {
                let n = self.scalar(v, l)?;
                if n.fract() != 0. || !(0. ..=10_000.).contains(&n) {
                    return Err(self.error("E_ARG", "n 需要 0–10,000 的整数", l));
                }
                Ok(Some(n as usize))
            }
        }
    }
    pub(crate) fn value_method(
        &self,
        receiver: V,
        name: &str,
        pos: Vec<V>,
        a: Args,
        l: Loc,
    ) -> Result<V> {
        match receiver {
            V::List(mut xs) => {
                if !matches!(name, "append" | "set") {
                    return Err(self.error("E_CALL", format!("未知列表方法 {name}"), l));
                }
                let a = self.value_args(&format!("list.{name}"), &pos, a, l)?;
                match name {
                    "append" => {
                        if xs.len() >= 100_000 {
                            return Err(self.error("E_LIMIT", "列表长度超过 100,000 上限", l));
                        }
                        xs.push(a["value"].clone());
                        Ok(V::List(xs))
                    }
                    "set" => {
                        let idx = self.resolve_list_index(&a["index"], xs.len(), l)?;
                        xs[idx] = a["value"].clone();
                        Ok(V::List(xs))
                    }
                    _ => unreachable!(),
                }
            }
            V::Dict(mut d) => {
                if !matches!(name, "keys" | "values" | "items" | "get" | "set" | "update") {
                    return Err(self.error("E_CALL", format!("未知字典方法 {name}"), l));
                }
                let a = self.value_args(&format!("dict.{name}"), &pos, a, l)?;
                Ok(match name {
                    "keys" => V::List(d.keys().map(V::text).collect()),
                    "values" => V::List(d.values().cloned().collect()),
                    "items" => V::List(
                        d.iter()
                            .map(|(k, v)| V::List(vec![V::text(k), v.clone()].into()))
                            .collect(),
                    ),
                    "get" => d
                        .get(&self.key(&a["key"], l)?)
                        .cloned()
                        .unwrap_or_else(|| a.get("default").cloned().unwrap_or(V::Null)),
                    "set" => {
                        d.insert(self.key(&a["key"], l)?, a["value"].clone());
                        V::Dict(d)
                    }
                    "update" => {
                        let V::Dict(other) = &a["other"] else {
                            return Err(self.error("E_TYPE", "update 需要字典", l));
                        };
                        for (k, v) in other.iter() {
                            d.insert(k.clone(), v.clone());
                        }
                        V::Dict(d)
                    }
                    _ => unreachable!(),
                })
            }
            V::Map(m) => {
                if !matches!(name, "keys" | "values" | "items" | "get") {
                    return Err(self.error("E_CALL", format!("未知数据表方法 {name}"), l));
                }
                let a = self.value_args(&format!("dict.{name}"), &pos, a, l)?;
                Ok(match name {
                    "keys" => V::List(m.keys().map(V::text).collect()),
                    "values" => V::List(m.values().cloned().collect()),
                    "items" => V::List(
                        m.iter()
                            .map(|(k, v)| V::List(vec![V::text(k), v.clone()].into()))
                            .collect(),
                    ),
                    "get" => m
                        .get(&self.key(&a["key"], l)?)
                        .cloned()
                        .unwrap_or_else(|| a.get("default").cloned().unwrap_or(V::Null)),
                    _ => unreachable!(),
                })
            }
            V::Cmap(cm) => {
                let a = self.value_args(&format!("cmap.{name}"), &pos, a, l)?;
                match name {
                    "sample" => cm
                        .sample(self.scalar(&a["t"], l)?)
                        .map(|c| V::Color(Rc::new(c))),
                    "colors" => cm
                        .colors(self.color_count(&a, l)?)
                        .map(|v| V::List(v.into_iter().map(|c| V::Color(Rc::new(c))).collect())),
                    "reversed" => Ok(V::Cmap(cm.reversed())),
                    _ => Err("未知 cmap 方法"),
                }
                .map_err(|m| self.error("E_COLOR", m, l))
            }
            _ => self.geometry_method(receiver, name, pos, a, l),
        }
    }
    pub(crate) fn collection_builtin(
        &mut self,
        name: &str,
        pos: &[V],
        a: Args,
        l: Loc,
    ) -> Option<Result<V>> {
        if !["dict", "enumerate", "zip", "cmap", "cmap_names", "palette"].contains(&name) {
            return None;
        }
        Some((|| {
            if name == "zip" {
                if a.keys().any(|k| !k.starts_with("__")) {
                    return Err(self.error("E_ARG", "zip 只接受位置参数", l));
                }
                let seq = pos
                    .iter()
                    .map(|v| self.sequence(v.clone(), l))
                    .collect::<Result<Vec<_>>>()?;
                let n = seq.iter().map(Vec::len).min().unwrap_or(0);
                return Ok(V::List(
                    (0..n)
                        .map(|i| V::List(seq.iter().map(|s| s[i].clone()).collect()))
                        .collect(),
                ));
            }
            let a = self.value_args(name, pos, a, l)?;
            Ok(match name {
                "dict" => {
                    if let Some(src) = a.get("src") {
                        let path = resolve(&self.file, &self.key(src, l)?);
                        let bytes = self
                            .host
                            .read(&path, &self.file, l)
                            .map_err(|e| self.error("E_DATA", e.message, l))?;
                        crate::data::load("dict", &path, &bytes, &self.file, l)?
                    } else {
                        V::Dict(IndexMap::new().into())
                    }
                }
                "enumerate" => {
                    let start = a
                        .get("start")
                        .map(|v| self.scalar(v, l))
                        .transpose()?
                        .unwrap_or(0.);
                    let values = self.sequence(a["seq"].clone(), l)?;
                    let end = start + values.len().saturating_sub(1) as f64;
                    if start.fract() != 0.
                        || start.abs() > 9_007_199_254_740_991.
                        || end.abs() > 9_007_199_254_740_991.
                    {
                        return Err(self.error("E_ARG", "enumerate 编号需要可精确表示的整数", l));
                    }
                    V::List(
                        values
                            .into_iter()
                            .enumerate()
                            .map(|(i, v)| V::List(vec![V::num(start + i as f64), v].into()))
                            .collect(),
                    )
                }
                "cmap_names" => {
                    let cat = a
                        .get("category")
                        .filter(|v| !matches!(v, V::Null))
                        .map(|v| self.key(v, l))
                        .transpose()?;
                    if a.get("reversed").is_some_and(|v| !matches!(v, V::Bool(_))) {
                        return Err(self.error("E_TYPE", "reversed 需要布尔值", l));
                    }
                    V::List(
                        crate::colormap::names(cat.as_deref(), yes(&a, "reversed", false))
                            .map_err(|m| self.error("E_COLOR", m, l))?
                            .into_iter()
                            .map(V::text)
                            .collect(),
                    )
                }
                "cmap" | "palette" => {
                    let preset_name = a
                        .get("name")
                        .map(|v| self.key(v, l))
                        .transpose()?
                        .unwrap_or_else(|| {
                            if name == "palette" {
                                "tab10".into()
                            } else {
                                "viridis".into()
                            }
                        });
                    let cm = crate::colormap::Colormap::get(&preset_name).ok_or_else(|| {
                        self.error("E_COLOR", format!("未知配色 {preset_name}"), l)
                    })?;
                    if name == "palette" {
                        V::List(
                            cm.colors(self.color_count(&a, l)?)
                                .map_err(|m| self.error("E_COLOR", m, l))?
                                .into_iter()
                                .map(|c| V::Color(Rc::new(c)))
                                .collect(),
                        )
                    } else {
                        V::Cmap(cm)
                    }
                }
                _ => unreachable!(),
            })
        })())
    }
    pub(crate) fn resolve_list_index(&self, idx_val: &V, len: usize, l: Loc) -> Result<usize> {
        let i = self.scalar(idx_val, l)?;
        if i.fract() != 0. || i < (isize::MIN as f64) || i > (isize::MAX as f64) {
            return Err(self.error("E_INDEX", "索引超出范围", l));
        }
        let idx = i as isize;
        let n = len as isize;
        let resolved = if idx < 0 { n + idx } else { idx };
        if resolved < 0 || resolved >= n {
            return Err(self.error("E_INDEX", "索引超出范围", l));
        }
        Ok(resolved as usize)
    }
    fn slice_bound(&self, v: Option<&V>, l: Loc) -> Result<Option<isize>> {
        let Some(v) = v else {
            return Ok(None);
        };
        if matches!(v.value(), V::Null) {
            return Ok(None);
        }
        let n = self.scalar(v, l)?;
        if n.fract() != 0. || n < (i32::MIN as f64) || n > (i32::MAX as f64) {
            return Err(self.error("E_INDEX", "切片索引必须为整数", l));
        }
        Ok(Some(n as isize))
    }
    fn slice_indices(&self, len: usize, start: Option<&V>, stop: Option<&V>, step: Option<&V>, l: Loc) -> Result<Vec<usize>> {
        let step = self.slice_bound(step, l)?.unwrap_or(1);
        if step == 0 {
            return Err(self.error("E_INDEX", "切片步长不能为 0", l));
        }
        let n = len as isize;
        let start_opt = self.slice_bound(start, l)?;
        let stop_opt = self.slice_bound(stop, l)?;
        let mut out = Vec::new();
        if step > 0 {
            let mut i = match start_opt {
                None => 0,
                Some(s) if s < 0 => (n + s).max(0),
                Some(s) => s.min(n),
            };
            let end = match stop_opt {
                None => n,
                Some(e) if e < 0 => (n + e).max(0),
                Some(e) => e.min(n),
            };
            while i < end {
                out.push(i as usize);
                i += step;
            }
        } else {
            let mut i = match start_opt {
                None => n - 1,
                Some(s) if s < 0 => n + s,
                Some(s) => s.min(n - 1),
            };
            let end = match stop_opt {
                None => -1,
                Some(e) if e < 0 => (n + e).max(-1),
                Some(e) => e,
            };
            while i > end {
                if i >= 0 && i < n {
                    out.push(i as usize);
                }
                i += step;
            }
        }
        Ok(out)
    }
    pub(crate) fn eval_slice(
        &self,
        target: V,
        start: Option<V>,
        stop: Option<V>,
        step: Option<V>,
        l: Loc,
    ) -> Result<V> {
        match target.value() {
            V::List(vs) => {
                let indices = self.slice_indices(
                    vs.len(),
                    start.as_ref(),
                    stop.as_ref(),
                    step.as_ref(),
                    l,
                )?;
                Ok(V::List(indices.into_iter().map(|i| vs[i].clone()).collect()))
            }
            V::Text(text, raw) => {
                let chars: Vec<char> = text.chars().collect();
                let indices = self.slice_indices(
                    chars.len(),
                    start.as_ref(),
                    stop.as_ref(),
                    step.as_ref(),
                    l,
                )?;
                let sliced: String = indices.into_iter().map(|i| chars[i]).collect();
                Ok(V::Text(sliced, *raw))
            }
            _ => Err(self.error("E_INDEX", "对象不支持切片", l)),
        }
    }
    pub(crate) fn update_collection_path(
        &self,
        target: &V,
        indices: &[(V, Loc)],
        op: Option<&str>,
        rhs: V,
        l: Loc,
    ) -> Result<V> {
        let Some(((idx, idx_loc), rest)) = indices.split_first() else {
            return if let Some(op) = op {
                self.binary(op, target, &rhs, l)
            } else {
                Ok(rhs)
            };
        };
        match target.value() {
            V::Dict(map) => {
                let k = self.key(idx, *idx_loc)?;
                let updated = if rest.is_empty() && op.is_none() {
                    rhs
                } else {
                    let existing = map.get(&k).ok_or_else(|| {
                        self.error("E_INDEX", format!("不存在数据列或字典键 {k}"), *idx_loc)
                    })?;
                    self.update_collection_path(existing, rest, op, rhs, l)?
                };
                let mut next = (**map).clone();
                next.insert(k, updated);
                Ok(V::Dict(next.into()))
            }
            V::List(items) => {
                let pos = self.resolve_list_index(idx, items.len(), *idx_loc)?;
                let updated = if rest.is_empty() && op.is_none() {
                    rhs
                } else {
                    self.update_collection_path(&items[pos], rest, op, rhs, l)?
                };
                let mut next = (**items).clone();
                next[pos] = updated;
                Ok(V::List(next.into()))
            }
            _ => Err(self.error("E_INDEX", "对象不支持下标赋值", *idx_loc)),
        }
    }
    fn run_comp_clauses(
        &mut self,
        clauses: &[CompClause],
        scope: &Scope,
        iterations: &mut usize,
        l: Loc,
        emit: &mut dyn FnMut(&mut Self, &Scope) -> Result<()>,
    ) -> Result<()> {
        let Some((clause, rest)) = clauses.split_first() else {
            return emit(self, scope);
        };
        let seq_val = self.eval(&clause.iter, scope)?;
        let items = self.sequence(seq_val, l)?;
        for item in items {
            *iterations += 1;
            if *iterations > 10_000 {
                return Err(self.error("E_LIMIT", "循环次数超过 10,000", l));
            }
            let child = Environment::child(scope);
            let bindings = self.bind_pattern(&clause.pattern, item, l)?;
            child.borrow_mut().values.extend(bindings);
            self.query_path.push(*iterations as u64);
            let step_res = (|| -> Result<()> {
                for cond in &clause.conds {
                    match self.eval(cond, &child)? {
                        V::Bool(true) => {}
                        V::Bool(false) => return Ok(()),
                        _ => return Err(self.error("E_TYPE", "条件必须为布尔值", cond.loc)),
                    }
                }
                self.run_comp_clauses(rest, &child, iterations, l, emit)
            })();
            self.query_path.pop();
            step_res?;
        }
        Ok(())
    }
    pub(crate) fn eval_list_comp(
        &mut self,
        body: &Expr,
        clauses: &[CompClause],
        scope: &Scope,
        l: Loc,
    ) -> Result<V> {
        let mut out = Vec::new();
        let mut iterations = 0usize;
        self.run_comp_clauses(clauses, scope, &mut iterations, l, &mut |eng, child| {
            out.push(eng.eval(body, child)?);
            Ok(())
        })?;
        Ok(V::List(out.into()))
    }
    pub(crate) fn eval_dict_comp(
        &mut self,
        key_expr: &Expr,
        val_expr: &Expr,
        clauses: &[CompClause],
        scope: &Scope,
        l: Loc,
    ) -> Result<V> {
        let mut out = IndexMap::new();
        let mut iterations = 0usize;
        self.run_comp_clauses(clauses, scope, &mut iterations, l, &mut |eng, child| {
            let k_val = eng.eval(key_expr, child)?;
            let k = eng.key(&k_val, key_expr.loc)?;
            let v = eng.eval(val_expr, child)?;
            out.insert(k, v);
            Ok(())
        })?;
        Ok(V::Dict(out.into()))
    }
}
