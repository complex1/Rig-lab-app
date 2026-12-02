use super::*;
#[derive(Clone, Debug)]
pub enum EffectEdit {
    Add { node: Id, kind: EffectKind },
    Update { node: Id, effect: LayerEffect },
    Move { node: Id, effect: Id, delta: i32 },
    Remove { node: Id, effect: Id },
}
impl From<EffectEdit> for Edit {
    fn from(e: EffectEdit) -> Self {
        Self::Effects(Box::new(e))
    }
}
pub(super) fn create(doc: &mut Document, edit: EffectEdit) -> Result<Patch> {
    let mut d = doc.clone();
    let node = match &edit {
        EffectEdit::Add { node, .. }
        | EffectEdit::Update { node, .. }
        | EffectEdit::Move { node, .. }
        | EffectEdit::Remove { node, .. } => *node,
    };
    editable(&d, node)?;
    match edit {
        EffectEdit::Add { kind, .. } => {
            let id = d.ids.allocate()?;
            let e = LayerEffect {
                id,
                name: kind.label().into(),
                enabled: true,
                kind,
            };
            d.artwork.filters.entry(node).or_default().push(e);
        }
        EffectEdit::Update { effect, .. } => {
            let e = d
                .artwork
                .filters
                .get_mut(&node)
                .and_then(|s| s.iter_mut().find(|e| e.id == effect.id))
                .context("Effect no longer exists")?;
            ensure!(
                std::mem::discriminant(&e.kind) == std::mem::discriminant(&effect.kind),
                "Add a new effect to change its type; existing animation belongs to the current type"
            );
            *e = effect;
        }
        EffectEdit::Move { effect, delta, .. } => {
            let stack = d
                .artwork
                .filters
                .get_mut(&node)
                .context("Effect stack missing")?;
            let index = stack
                .iter()
                .position(|e| e.id == effect)
                .context("Effect missing")?;
            let to = index as i64 + delta as i64;
            ensure!(
                (0..stack.len() as i64).contains(&to),
                "Effect is already at the end of the stack"
            );
            let e = stack.remove(index);
            stack.insert(to as usize, e);
        }
        EffectEdit::Remove { effect, .. } => {
            let stack = d
                .artwork
                .filters
                .get_mut(&node)
                .context("Effect stack missing")?;
            let index = stack
                .iter()
                .position(|e| e.id == effect)
                .context("Effect missing")?;
            stack.remove(index);
            if stack.is_empty() {
                d.artwork.filters.remove(&node);
            }
        }
    }
    let context = d.clone();
    d.controls.prune(&context);
    let context = d.clone();
    d.animation
        .tracks
        .retain(|_, t| context.channel_is_valid(t));
    d.validate()?;
    doc.ids.next = d.ids.next;
    let mut patches = vec![Patch::Artwork(Box::new(d.artwork))];
    if d.controls != doc.controls {
        patches.push(Patch::Controls(Box::new(d.controls)));
    }
    for (id, t) in &doc.animation.tracks {
        if !d.animation.tracks.contains_key(id) {
            patches.push(Patch::AnimationTrack(t.id, None));
        }
    }
    Ok(Patch::Batch(patches))
}
