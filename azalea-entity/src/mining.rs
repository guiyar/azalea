use azalea_block::{BlockBehavior, BlockTrait};
use azalea_registry::{
    builtin::{BlockKind, MobEffect},
    item::{ItemStack, components::Tool},
};

use crate::{ActiveEffects, Attributes, FluidOnEyes, Physics};

/// How much progress is made towards mining the block per tick, as a
/// percentage.
///
/// If this is 1, then the block gets broken instantly.
///
/// You can divide 1 by this and then round up to get the number of ticks it
/// takes to mine the block.
///
/// The player inventory is needed to check your armor and offhand for modifiers
/// to your mining speed.
pub fn get_mine_progress(
    block: &dyn BlockTrait,
    held_item: &ItemStack,
    fluid_on_eyes: &FluidOnEyes,
    physics: &Physics,
    attributes: &Attributes,
    active_effects: &ActiveEffects,
) -> f32 {
    let block_behavior: BlockBehavior = block.behavior();

    let destroy_time = block_behavior.destroy_time;
    if destroy_time == -1. {
        return 0.;
    }
    let divisor = if has_correct_tool_for_drops(block, held_item) {
        30
    } else {
        100
    };

    let base_destroy_speed = destroy_speed(
        block.as_block_kind(),
        held_item,
        fluid_on_eyes,
        physics,
        attributes,
        active_effects,
    );
    (base_destroy_speed / destroy_time) / (divisor as f32)
}

fn has_correct_tool_for_drops(block: &dyn BlockTrait, item: &ItemStack) -> bool {
    if !block.behavior().requires_correct_tool_for_drops {
        return true;
    }
    let Some(tool) = item.get_component::<Tool>() else {
        return false;
    };
    let registry_block = block.as_block_kind();
    for rule in &tool.rules {
        if let Some(correct) = rule.correct_for_drops
            && rule.matches_block(registry_block)
        {
            return correct;
        }
    }

    false
}

/// Returns the destroy speed of the given block with the given tool, taking
/// enchantments and effects into account.
///
/// If the player is not holding anything, then `tool` should be
/// `ItemKind::Air`.
fn destroy_speed(
    block: BlockKind,
    tool: &ItemStack,
    _fluid_on_eyes: &FluidOnEyes,
    physics: &Physics,
    attributes: &Attributes,
    active_effects: &ActiveEffects,
) -> f32 {
    let mut speed = base_destroy_speed(block, tool);

    if speed > 1. {
        // efficiency enchantment
        speed += attributes.mining_efficiency.calculate() as f32;
    }

    if let Some(dig_speed_amplifier) = active_effects.get_dig_speed_amplifier() {
        speed *= 1. + (dig_speed_amplifier + 1) as f32 * 0.2;
    }

    if let Some(dig_slowdown) = active_effects.get_level(MobEffect::MiningFatigue) {
        let multiplier = match dig_slowdown {
            0 => 0.3,
            1 => 0.09,
            2 => 0.0027,
            _ => 8.1E-4,
        };
        speed *= multiplier;
    }

    speed *= attributes.block_break_speed.calculate() as f32;

    // TODO
    // if **fluid_on_eyes == FluidKind::Water
    //     && enchantments::get_enchant_level(registry::Enchantment::AquaAffinity,
    // player_inventory)         == 0
    // {
    //     base_destroy_speed /= 5.;
    // }

    if !physics.on_ground {
        speed /= 5.;
    }

    speed
}

fn base_destroy_speed(block: BlockKind, item: &ItemStack) -> f32 {
    let tool = item.get_component::<Tool>();
    let Some(tool) = tool else { return 1. };
    for rule in &tool.rules {
        if let Some(speed) = rule.speed
            && rule.matches_block(block)
        {
            return speed;
        }
    }
    tool.default_mining_speed
}

#[cfg(test)]
mod tests {
    use super::*;
    use azalea_block::BlockState;
    use azalea_registry::builtin::ItemKind;

    #[test]
    fn every_mining_tool_tier_resolves_its_block_tags() {
        use ItemKind::*;
        let targets = [
            BlockKind::Stone,
            BlockKind::Dirt,
            BlockKind::OakLog,
            BlockKind::HayBlock,
        ];
        let tiers = [
            ([WoodenPickaxe, WoodenShovel, WoodenAxe, WoodenHoe], 2.),
            ([StonePickaxe, StoneShovel, StoneAxe, StoneHoe], 4.),
            ([CopperPickaxe, CopperShovel, CopperAxe, CopperHoe], 5.),
            ([IronPickaxe, IronShovel, IronAxe, IronHoe], 6.),
            ([DiamondPickaxe, DiamondShovel, DiamondAxe, DiamondHoe], 8.),
            ([NetheritePickaxe, NetheriteShovel, NetheriteAxe, NetheriteHoe], 9.),
            ([GoldenPickaxe, GoldenShovel, GoldenAxe, GoldenHoe], 12.),
        ];
        for (items, expected_speed) in tiers {
            for (item, block) in items.into_iter().zip(targets) {
                let stack = ItemStack::from(item);
                assert_eq!(
                    base_destroy_speed(block, &stack),
                    expected_speed,
                    "{item:?} on {block:?}"
                );
            }
        }

        for sword in [WoodenSword, StoneSword, CopperSword, IronSword, DiamondSword,
            NetheriteSword, GoldenSword] {
            let stack = ItemStack::from(sword);
            assert_eq!(base_destroy_speed(BlockKind::Cobweb, &stack), 15.);
            assert_eq!(base_destroy_speed(BlockKind::Bamboo, &stack), f32::MAX);
        }
        let shears = ItemStack::from(Shears);
        assert_eq!(base_destroy_speed(BlockKind::Cobweb, &shears), 15.);
        assert_eq!(base_destroy_speed(BlockKind::WhiteWool, &shears), 5.);
    }

    #[test]
    fn all_default_tools_have_a_positive_fallback_mining_speed() {
        for id in 0..=ItemKind::MAX_ID {
            let Ok(item) = ItemKind::try_from(id) else {
                continue;
            };
            let stack = ItemStack::from(item);
            let Some(tool) = stack.get_component::<Tool>() else {
                continue;
            };
            assert_eq!(tool.default_mining_speed, 1., "{item:?}");
            for block in [BlockKind::Dirt, BlockKind::Stone, BlockKind::OakLog,
                BlockKind::HayBlock, BlockKind::WhiteWool, BlockKind::Cobweb] {
                assert!(
                    base_destroy_speed(block, &stack) > 0.,
                    "{item:?} cannot mine {block:?}"
                );
            }
        }
    }

    #[test]
    fn filled_server_tag_membership_takes_precedence() {
        use azalea_core::identifier::Identifier;
        use azalea_registry::{HolderSet, item::components::ToolRule};

        let rule = ToolRule {
            blocks: HolderSet::Named {
                key: Identifier::new("minecraft:mineable/pickaxe"),
                contents: vec![Identifier::new("minecraft:dirt")],
            },
            ..Default::default()
        };
        assert!(rule.matches_block(BlockKind::Dirt));
        assert!(!rule.matches_block(BlockKind::Stone));
    }

    #[test]
    fn mining_tier_controls_correct_drops() {
        let stone = BlockState::from(BlockKind::Stone);
        let ore = BlockState::from(BlockKind::DiamondOre);
        let wooden = ItemStack::from(ItemKind::WoodenPickaxe);
        let iron = ItemStack::from(ItemKind::IronPickaxe);
        assert!(has_correct_tool_for_drops(stone.to_trait(), &wooden));
        assert!(!has_correct_tool_for_drops(ore.to_trait(), &wooden));
        assert!(has_correct_tool_for_drops(ore.to_trait(), &iron));
    }
}
