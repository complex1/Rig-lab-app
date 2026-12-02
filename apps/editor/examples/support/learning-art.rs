//! Original Nova vector artwork and shared fixture helpers.
use anyhow::Result;
use scene_core::*;
pub(crate) fn source(simple: bool, turn: bool) -> String {
    let head = if turn {
        r##"<g id="head-views" data-name="Head views">
<g id="view-front" data-name="Front"><ellipse cx="480" cy="220" rx="51" ry="61" fill="#efbd99"/><path d="M430 215Q420 143 480 151Q537 145 532 213L516 188Q480 203 444 187Z" fill="#263b45"/><circle cx="462" cy="220" r="4" fill="#263b45"/><circle cx="498" cy="220" r="4" fill="#263b45"/><path d="M469 246Q481 254 494 245" fill="none" stroke="#a46a56" stroke-width="3"/></g>
<g id="view-quarter" data-name="Quarter"><ellipse cx="482" cy="220" rx="45" ry="61" fill="#efbd99"/><path d="M438 211Q426 146 483 151Q534 150 528 212L513 190Q485 200 450 184Z" fill="#263b45"/><circle cx="482" cy="220" r="4" fill="#263b45"/><circle cx="510" cy="219" r="3.5" fill="#263b45"/><path d="M505 221L514 235L502 237M484 248Q495 253 507 245" fill="none" stroke="#a46a56" stroke-width="3"/></g>
<g id="view-side" data-name="Side"><path d="M460 168Q510 145 520 193L521 217L535 232L521 238Q523 273 486 280Q458 267 453 234Z" fill="#efbd99"/><path d="M453 228Q424 166 476 153Q519 145 521 195L496 188L481 215L477 240Z" fill="#263b45"/><circle cx="514" cy="217" r="3.5" fill="#263b45"/><path d="M511 251L521 248" stroke="#a46a56" stroke-width="3"/></g></g>"##
    } else {
        r##"<g id="head" data-name="Head"><ellipse id="head-base" data-name="Head silhouette" cx="480" cy="220" rx="51" ry="61" fill="#efbd99"/><path id="hair" data-name="Hair" d="M430 215Q420 143 480 151Q537 145 532 213L516 188Q480 203 444 187Z" fill="#263b45"/><circle id="eye-back" cx="462" cy="220" r="4" fill="#263b45"/><circle id="eye-front" cx="498" cy="220" r="4" fill="#263b45"/><path id="smile" d="M469 246Q481 254 494 245" fill="none" stroke="#a46a56" stroke-width="3" stroke-linecap="round"/></g>"##
    };
    let limbs = if simple {
        ""
    } else {
        r##"
<path id="arm-back-upper" data-name="Back upper sleeve" d="M427 286Q440 290 430 312L399 371Q385 385 373 369Q370 359 378 346L411 291Z" fill="#41ab9b" stroke="#286b64" stroke-width="2"/>
<path id="arm-back-lower" data-name="Back forearm" d="M375 361Q385 354 396 365L414 416Q419 433 405 438Q392 438 388 423L372 377Z" fill="#efbd99"/>
<ellipse id="hand-back" data-name="Back hand" cx="407" cy="435" rx="14" ry="18" fill="#efbd99"/>
<path id="leg-back-upper" data-name="Back thigh artwork" d="M433 389L478 394L468 506L425 507Z" fill="#263c55"/>
<path id="leg-back-lower" data-name="Back shin artwork" d="M425 497L468 499L471 601L430 601Z" fill="#263c55"/><circle id="knee-back" data-name="Back knee overlap" cx="445" cy="500" r="22" fill="#263c55"/>
<path id="foot-back" data-name="Back shoe" d="M430 585H471V616H408Q403 599 430 596Z" fill="#152b3a"/>
<path id="leg-front-upper" data-name="Front thigh artwork" d="M482 394L527 389L540 505L495 507Z" fill="#34516c"/>
<path id="leg-front-lower" data-name="Front shin artwork" d="M495 499L540 497L535 601L494 601Z" fill="#34516c"/><circle id="knee-front" data-name="Front knee overlap" cx="520" cy="500" r="23" fill="#34516c"/>
<path id="foot-front" data-name="Front shoe" d="M494 585H535V596Q564 599 560 616H494Z" fill="#152b3a"/>"##
    };
    let front_arm = if simple {
        ""
    } else {
        r##"<path id="arm-front-upper" data-name="Front upper sleeve" d="M530 286Q544 278 552 296L588 356Q596 373 582 380Q569 384 561 367L527 309Z" fill="#63d0b9" stroke="#286b64" stroke-width="2"/><path id="arm-front-lower" data-name="Front forearm" d="M566 363Q578 356 588 369L574 427Q570 441 557 436Q549 430 552 417Z" fill="#efbd99"/><ellipse id="hand-front" data-name="Front hand" cx="561" cy="436" rx="14" ry="18" fill="#efbd99"/>"##
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="960" height="720"><rect id="backdrop" data-name="Backdrop" width="960" height="720" fill="#e9f0ed"/><circle id="sun" cx="735" cy="170" r="58" fill="#f1d5a1"/><path id="ground" d="M0 615Q250 580 480 614T960 600V720H0Z" fill="#c9ddd2"/><ellipse id="shadow" cx="481" cy="626" rx="139" ry="17" fill="#28473d" opacity=".12"/><g id="character" data-name="Nova">{limbs}<path id="torso" data-name="Torso" d="M432 282Q480 270 528 282L550 400Q480 422 410 400Z" fill="#63d0b9" stroke="#286b64" stroke-width="3"/><path id="neck" d="M462 259H498V292Q480 303 462 292Z" fill="#efbd99"/>{front_arm}{head}</g></svg>"##
    )
}
pub(crate) fn id(d: &Document, source: &str) -> Id {
    let mut id = 0;
    d.root.visit(0, &mut |n, _| {
        if n.source_id == source {
            id = n.id;
        }
    });
    assert_ne!(id, 0, "Missing {source}");
    id
}
pub(crate) fn bone(
    d: &mut Document,
    h: &mut History,
    name: &str,
    parent: Option<Id>,
    head: [f64; 2],
    tip: [f64; 2],
) -> Result<Id> {
    let id = d.ids.next;
    h.execute(
        d,
        "Create learning bone",
        Edit::CreateBone {
            name: name.into(),
            parent,
            head,
            tip,
        },
    )?;
    Ok(id)
}
