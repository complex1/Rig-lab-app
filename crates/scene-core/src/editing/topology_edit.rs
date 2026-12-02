use super::*;
use std::collections::BTreeSet;
#[derive(Clone, Debug)]
pub struct TopologyEdit {
    pub node: Id,
    pub operation: TopologyOp,
    pub clear_point_animation: bool,
}
impl From<TopologyEdit> for Edit {
    fn from(e: TopologyEdit) -> Self {
        Edit::Topology(Box::new(e))
    }
}
#[derive(Clone, Debug, Default)]
pub struct TopologyImpact {
    pub shapes: Vec<Id>,
    pub clips: Vec<Id>,
    pub point_tracks: usize,
    pub action_point_tracks: usize,
    pub correctives: usize,
    pub weighted_bindings: usize,
}

pub fn topology_impact(doc: &Document, node: Id) -> Result<TopologyImpact> {
    let geometry = node_geometry(doc, node)?.id;
    let mut result = TopologyImpact::default();
    doc.root.visit(0, &mut |n, _| match n.content {
        Content::Path { geometry: id, .. } if id == geometry => result.shapes.push(n.id),
        Content::Group { clip: Some(id), .. } if id == geometry => result.clips.push(n.id),
        _ => {}
    });
    let point_track = |t: &&Track| matches!(t.target,Channel::PointOffset {node,..}if result.shapes.contains(&node));
    result.point_tracks = doc.animation.tracks.values().filter(point_track).count();
    result.action_point_tracks = doc
        .controls
        .actions
        .values()
        .map(|a| a.tracks.values().filter(point_track).count())
        .sum();
    result.correctives = doc
        .controls
        .correctives
        .values()
        .filter(|c| result.shapes.contains(&c.node))
        .count();
    result.weighted_bindings = doc
        .skeleton
        .bindings
        .iter()
        .filter(|(n, b)| result.shapes.contains(n) && matches!(b, Binding::Weighted { .. }))
        .count();
    result.weighted_bindings += doc
        .motion
        .rigs
        .values()
        .flat_map(|r| &r.variants)
        .flat_map(|v| &v.bindings)
        .filter(|(n, b)| result.shapes.contains(n) && matches!(b, Binding::Weighted { .. }))
        .count();
    Ok(result)
}
fn repair_binding(binding: &mut Binding, change: &TopologyChange) -> Result<()> {
    if let Binding::Weighted { weights, .. } = binding {
        let old = weights.clone();
        let mut repaired = BTreeMap::new();
        for id in change.geometry.points.keys() {
            let value = if let Some(terms) = change.stencils.get(id) {
                let mut mixed = Vec::new();
                for (source, coefficient) in terms {
                    for influence in &old[source] {
                        mixed.push(Influence {
                            bone: influence.bone,
                            weight: influence.weight * coefficient,
                        });
                    }
                }
                normalize_weights(mixed)?
            } else {
                old.get(id)
                    .context("New control point lacks a weight interpolation rule")?
                    .clone()
            };
            repaired.insert(*id, value);
        }
        *weights = repaired;
    }
    Ok(())
}
pub(super) fn create(doc: &mut Document, e: TopologyEdit) -> Result<Patch> {
    ensure!(
        !doc.artwork.texts.contains_key(&e.node),
        "Convert text to outlines before changing topology"
    );
    let geometry = node_geometry(doc, e.node)?.clone();
    let impact = topology_impact(doc, e.node)?;
    for node in impact.shapes.iter().chain(&impact.clips) {
        editable(doc, *node)?;
    }
    ensure!(
        !doc.motion
            .combinations
            .values()
            .any(|c| impact.shapes.contains(&c.output)),
        "Bake or remove the live Boolean result before editing its topology"
    );
    let change = topology_change(&geometry, &doc.ids, e.operation)?;
    if change.geometry == geometry {
        return Ok(Patch::None);
    }
    let dependencies = impact.point_tracks + impact.action_point_tracks + impact.correctives;
    ensure!(
        dependencies == 0 || e.clear_point_animation,
        "Point animation/correctives are present. Review and enable removal of affected point animation before editing topology"
    );
    let users = impact.shapes.iter().copied().collect::<BTreeSet<_>>();
    let mut candidate = doc.clone();
    candidate.ids = change.ids.clone();
    candidate
        .geometries
        .insert(geometry.id, change.geometry.clone());
    let mut patches = vec![Patch::Geometry(Box::new(change.geometry.clone()))];
    for node in &impact.shapes {
        if let Some(binding) = candidate.skeleton.bindings.get_mut(node) {
            repair_binding(binding, &change)?;
            patches.push(Patch::SkinBinding(*node, Some(binding.clone())));
        }
    }
    let mut motion = candidate.motion.clone();
    for r in motion.rigs.values_mut() {
        for variant in &mut r.variants {
            for (node, binding) in &mut variant.bindings {
                if users.contains(node) {
                    repair_binding(binding, &change)?;
                }
            }
        }
    }
    if motion != candidate.motion {
        candidate.motion = motion.clone();
        patches.push(Patch::Motion(Box::new(motion)));
    }
    if dependencies > 0 {
        let remove =
            |t: &Track| matches!(t.target,Channel::PointOffset {node,..}if users.contains(&node));
        let removed = candidate
            .animation
            .tracks
            .values()
            .filter(|t| remove(t))
            .map(|t| t.id)
            .collect::<Vec<_>>();
        for id in removed {
            candidate.animation.tracks.remove(&id);
            patches.push(Patch::AnimationTrack(id, None));
        }
        for action in candidate.controls.actions.values_mut() {
            action.tracks.retain(|_, t| !remove(t));
            action
                .reference
                .retain(|id, _| action.tracks.contains_key(id));
        }
        candidate
            .controls
            .correctives
            .retain(|_, c| !users.contains(&c.node));
        loop {
            let empty = candidate
                .controls
                .actions
                .iter()
                .filter(|(_, a)| a.tracks.is_empty())
                .map(|(id, _)| *id)
                .collect::<BTreeSet<_>>();
            if empty.is_empty() {
                break;
            }
            candidate
                .controls
                .actions
                .retain(|id, _| !empty.contains(id));
            let clips = candidate
                .controls
                .clips
                .iter()
                .filter(|(_, c)| empty.contains(&c.action))
                .map(|(id, _)| *id)
                .collect::<BTreeSet<_>>();
            candidate.controls.clips.retain(|id, _| !clips.contains(id));
            let dead =
                |t: &Track| matches!(t.target,Channel::ActionWeight(id)if clips.contains(&id));
            let removed = candidate
                .animation
                .tracks
                .values()
                .filter(|t| dead(t))
                .map(|t| t.id)
                .collect::<Vec<_>>();
            for id in removed {
                candidate.animation.tracks.remove(&id);
                patches.push(Patch::AnimationTrack(id, None));
            }
            for action in candidate.controls.actions.values_mut() {
                action.tracks.retain(|_, t| !dead(t));
                action
                    .reference
                    .retain(|id, _| action.tracks.contains_key(id));
            }
        }
        if candidate.controls != doc.controls {
            patches.push(Patch::Controls(Box::new(candidate.controls.clone())));
        }
    }
    candidate
        .validate_structure()
        .context("Topology would invalidate dependent scene data; existing artwork is unchanged")?;
    doc.ids = change.ids;
    Ok(Patch::Batch(patches))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Document, Id, Id) {
        let mut d = Document::new("Topology", 200, 100).unwrap();
        let mut h = History::default();
        let parent = d.root.id;
        h.execute(
            &mut d,
            "Line",
            ArtEdit::Draw {
                parent,
                name: "Line".into(),
                shape: DrawingShape::Polyline {
                    points: vec![[10., 50.], [190., 50.]],
                    closed: false,
                    smooth: false,
                },
                fill: None,
                outline: None,
                style: None,
            }
            .into(),
        )
        .unwrap();
        let n = d.root.children().unwrap()[0].id;
        let segment = node_geometry(&d, n).unwrap().contours[0].segments[0].id;
        (d, n, segment)
    }
    #[test]
    fn weighted_and_alternate_bindings_are_repaired_and_undo_is_exact() {
        let (mut d, node, segment) = fixture();
        let mut h = History::default();
        for x in [10., 190.] {
            h.execute(
                &mut d,
                "Bone",
                Edit::CreateBone {
                    parent: None,
                    head: [x, 50.],
                    tip: [x + 10., 50.],
                    name: "Bone".into(),
                },
            )
            .unwrap();
        }
        let bones = d.skeleton.bones.keys().copied().collect::<Vec<_>>();
        let points = node_geometry(&d, node)
            .unwrap()
            .points
            .keys()
            .copied()
            .collect::<Vec<_>>();
        h.execute(
            &mut d,
            "Bind",
            Edit::SetSkinBinding {
                node,
                binding: Some(Binding::Weighted {
                    allowed: bones.clone(),
                    weights: points
                        .iter()
                        .zip(&bones)
                        .map(|(p, b)| {
                            (
                                *p,
                                vec![Influence {
                                    bone: *b,
                                    weight: 1.,
                                }],
                            )
                        })
                        .collect(),
                }),
            },
        )
        .unwrap();
        let group = d.root.id;
        h.execute(
            &mut d,
            "Variant",
            MotionEdit::New(NewMotion::Rig {
                group,
                child: node,
                pose: None,
            })
            .into(),
        )
        .unwrap();
        let before = d.clone();
        h.execute(
            &mut d,
            "Split",
            TopologyEdit {
                node,
                operation: TopologyOp::Split { segment, t: 0.5 },
                clear_point_animation: false,
            }
            .into(),
        )
        .unwrap();
        let after = d.clone();
        let Binding::Weighted { weights, .. } = &d.skeleton.bindings[&node] else {
            panic!()
        };
        assert_eq!(weights.len(), 3);
        let added = node_geometry(&d, node)
            .unwrap()
            .points
            .keys()
            .find(|p| !points.contains(p))
            .unwrap();
        assert!(
            weights[added]
                .iter()
                .all(|i| (i.weight - 0.5).abs() < 1e-10)
        );
        let Binding::Weighted {
            weights: alternate, ..
        } = &d.motion.rigs.values().next().unwrap().variants[0].bindings[&node]
        else {
            panic!()
        };
        assert_eq!(weights, alternate);
        h.undo(&mut d).unwrap();
        let mut expected = before;
        expected.ids = d.ids.clone();
        assert_eq!(d, expected);
        h.redo(&mut d).unwrap();
        assert_eq!(d, after);
    }
    #[test]
    fn point_animation_cleanup_is_explicit_complete_reversible_and_alias_locks_apply() {
        let (mut d, node, segment) = fixture();
        let mut h = History::default();
        let p = node_geometry(&d, node).unwrap().contours[0].start;
        d.animation.shot.end = 3;
        h.execute(
            &mut d,
            "Point motion",
            Edit::SetAnimationKey {
                target: Channel::PointOffset { node, point: p },
                frame: 0,
                value: AnimValue::Vector([2., 0.]),
                interpolation: Interpolation::Linear,
            },
        )
        .unwrap();
        let track = *d.animation.tracks.keys().next().unwrap();
        h.execute(
            &mut d,
            "Action",
            Edit::NewControl(NewControl::Action {
                name: "Point action".into(),
                tracks: vec![track],
            }),
        )
        .unwrap();
        h.execute(
            &mut d,
            "Bone",
            Edit::CreateBone {
                parent: None,
                head: [0., 0.],
                tip: [10., 0.],
                name: "Bone".into(),
            },
        )
        .unwrap();
        let bone = *d.skeleton.bones.keys().next().unwrap();
        h.execute(
            &mut d,
            "Corrective",
            Edit::NewControl(NewControl::Corrective {
                name: "Correction".into(),
                node,
                bone,
                rest_angle: 0.,
                full_angle: 1.,
            }),
        )
        .unwrap();
        let action = *d.controls.actions.keys().next().unwrap();
        h.execute(
            &mut d,
            "Clip",
            Edit::NewControl(NewControl::Clip { action, start: 0 }),
        )
        .unwrap();
        let clip = *d.controls.clips.keys().next().unwrap();
        h.execute(
            &mut d,
            "Clip weight",
            Edit::SetAnimationKey {
                target: Channel::ActionWeight(clip),
                frame: 0,
                value: AnimValue::Scalar(0.5),
                interpolation: Interpolation::Linear,
            },
        )
        .unwrap();
        let before = d.clone();
        let op = TopologyOp::Split { segment, t: 0.5 };
        assert!(
            h.execute(
                &mut d,
                "Blocked",
                TopologyEdit {
                    node,
                    operation: op.clone(),
                    clear_point_animation: false
                }
                .into()
            )
            .is_err()
        );
        assert_eq!(d, before);
        h.execute(
            &mut d,
            "Reviewed split",
            TopologyEdit {
                node,
                operation: op,
                clear_point_animation: true,
            }
            .into(),
        )
        .unwrap();
        assert!(d.animation.tracks.is_empty());
        assert!(d.controls.clips.is_empty());
        assert!(
            d.controls
                .actions
                .values()
                .all(|a| a.tracks.is_empty() && a.reference.is_empty())
        );
        assert!(d.controls.correctives.is_empty());
        h.undo(&mut d).unwrap();
        let mut expected = before;
        expected.ids = d.ids.clone();
        assert_eq!(d, expected);
        h.execute(
            &mut d,
            "Alias",
            Edit::DuplicateLayer {
                node,
                linked_geometry: true,
            },
        )
        .unwrap();
        let copy = d.root.children().unwrap()[1].id;
        h.execute(
            &mut d,
            "Lock alias",
            Edit::SetLocked {
                node: copy,
                locked: true,
            },
        )
        .unwrap();
        let before = d.clone();
        assert!(
            h.execute(
                &mut d,
                "Locked",
                TopologyEdit {
                    node,
                    operation: TopologyOp::Delete { point: p },
                    clear_point_animation: true
                }
                .into()
            )
            .is_err()
        );
        assert_eq!(d, before);
    }
}
