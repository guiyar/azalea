use azalea_client::test_utils::prelude::*;
use azalea_core::{
    entity_id::MinecraftEntityId,
    position::{ChunkPos, Vec3},
};
use azalea_protocol::{
    common::movements::{PositionMoveRotation, RelativeMovements},
    packets::{
        ConnectionProtocol,
        game::{ClientboundRemoveEntities, ClientboundTeleportEntity},
    },
};
use azalea_registry::builtin::EntityKind;

#[test]
fn test_move_and_despawn_entity() {
    let _lock = init();

    let mut simulation = Simulation::new(ConnectionProtocol::Game);
    simulation.receive_packet(default_login_packet());

    simulation.receive_packet(make_basic_empty_chunk(ChunkPos::new(0, 0), (384 + 64) / 16));
    simulation.tick();

    simulation.receive_packet(make_basic_add_entity(EntityKind::Cow, 123, (0.5, 64., 0.5)));
    simulation.tick();

    simulation.receive_packet(ClientboundTeleportEntity {
        id: MinecraftEntityId(123),
        change: PositionMoveRotation {
            pos: Vec3::new(16., 0., 0.),
            delta: Vec3::ZERO,
            look_direction: Default::default(),
        },
        relative: RelativeMovements::all_relative(),
        on_ground: true,
    });
    simulation.receive_packet(ClientboundRemoveEntities {
        entity_ids: vec![MinecraftEntityId(123)],
    });
    simulation.tick();
}

#[test]
fn test_entity_equipment_updates_keep_other_slots_and_clear_empty_slots() {
    use azalea_entity::EntityEquipment;
    use azalea_protocol::packets::game::{
        ClientboundSetEquipment, c_set_equipment::EquipmentSlots,
    };
    use azalea_registry::{
        builtin::ItemKind,
        item::{ItemStack, components::EquipmentSlot},
    };

    let _lock = init();
    let mut simulation = Simulation::new(ConnectionProtocol::Game);
    simulation.receive_packet(default_login_packet());
    simulation.receive_packet(make_basic_empty_chunk(ChunkPos::new(0, 0), (384 + 64) / 16));
    simulation.tick();
    simulation.receive_packet(make_basic_add_entity(EntityKind::Horse, 123, (0.5, 64., 0.5)));
    simulation.receive_packet(ClientboundSetEquipment {
        entity_id: MinecraftEntityId(123),
        slots: EquipmentSlots {
            slots: vec![
                (EquipmentSlot::Saddle, ItemKind::Saddle.into()),
                (EquipmentSlot::Body, ItemKind::IronHorseArmor.into()),
            ],
        },
    });
    simulation.tick();

    let world = simulation.app.world_mut();
    let mut query = world.query::<(&MinecraftEntityId, &EntityEquipment)>();
    let (_, equipment) = query.iter(world).find(|(id, _)| id.0 == 123).unwrap();
    assert_eq!(equipment.get(EquipmentSlot::Saddle).unwrap().kind(), ItemKind::Saddle);
    assert_eq!(equipment.get(EquipmentSlot::Body).unwrap().kind(), ItemKind::IronHorseArmor);

    simulation.receive_packet(ClientboundSetEquipment {
        entity_id: MinecraftEntityId(123),
        slots: EquipmentSlots {
            slots: vec![(EquipmentSlot::Saddle, ItemStack::Empty)],
        },
    });
    simulation.tick();
    let world = simulation.app.world_mut();
    let (_, equipment) = query.iter(world).find(|(id, _)| id.0 == 123).unwrap();
    assert!(equipment.get(EquipmentSlot::Saddle).is_none());
    assert_eq!(equipment.get(EquipmentSlot::Body).unwrap().kind(), ItemKind::IronHorseArmor);
}
