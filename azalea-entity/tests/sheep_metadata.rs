#![cfg(feature = "bevy_ecs")]

use azalea_entity::{
    EntityDataItem, EntityDataValue,
    metadata::{SheepColor, SheepSheared, apply_default_metadata, apply_metadata},
};
use azalea_registry::{builtin::EntityKind, item::components::DyeColor};
use bevy_ecs::{prelude::*, world::CommandQueue};

#[test]
fn sheep_color_and_sheared_metadata() {
    let mut world = World::new();
    let entity = world.spawn_empty().id();
    let mut queue = CommandQueue::default();
    apply_default_metadata(
        &mut Commands::new(&mut queue, &world).entity(entity),
        EntityKind::Sheep,
    );
    queue.apply(&mut world);
    assert_eq!(world.get::<SheepColor>(entity).unwrap().0, DyeColor::White);
    assert!(!world.get::<SheepSheared>(entity).unwrap().0);

    let colors = [
        DyeColor::White, DyeColor::Orange, DyeColor::Magenta, DyeColor::LightBlue,
        DyeColor::Yellow, DyeColor::Lime, DyeColor::Pink, DyeColor::Gray,
        DyeColor::LightGray, DyeColor::Cyan, DyeColor::Purple, DyeColor::Blue,
        DyeColor::Brown, DyeColor::Green, DyeColor::Red, DyeColor::Black,
    ];
    for (id, color) in colors.into_iter().enumerate() {
        for sheared in [false, true] {
            apply_metadata(
                &mut Commands::new(&mut queue, &world).entity(entity),
                EntityKind::Sheep,
                vec![EntityDataItem {
                    index: 18,
                    value: EntityDataValue::Byte(id as u8 | (u8::from(sheared) << 4)),
                }],
            )
            .unwrap();
            queue.apply(&mut world);
            assert_eq!(world.get::<SheepColor>(entity).unwrap().0, color);
            assert_eq!(world.get::<SheepSheared>(entity).unwrap().0, sheared);
        }
    }
}
