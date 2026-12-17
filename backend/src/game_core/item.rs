

#[derive(Copy, Clone)]
pub enum PickaxeType {
    DiamondPickaxe,
    IronPickaxe,
    StonePickaxe,
    WoodPickaxe,
}

#[derive(Copy, Clone)]
pub enum SwordType {
    DiamondSword,
    IronSword,
    StoneSword,
    WoodSword,
}

#[derive(Copy, Clone)]
pub enum FoodType {
    Chicken,
    Beef,
}

#[derive(Copy, Clone)]
pub enum BlockType {
    Air,
    Grass,
    Dirt,
    Stone,
    Wood,
    IronStone,
    DiamondStone,
    Chest,
    CraftingTable,
    Bedrock,
}

#[derive(Copy, Clone)]
pub enum ThingType {
    Iron,
    Diamond,
}

#[derive(Copy, Clone)]
pub enum ItemType {
    Pickaxe(PickaxeType),
    Sword(SwordType),
    Food(FoodType),
    Block(BlockType),
    Thing(ThingType),
}

#[derive(Copy, Clone)]
pub struct ItemSlot {
    item: ItemType,
    count: u8,
}