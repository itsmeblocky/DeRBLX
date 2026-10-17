-- Physics Configurator Script for DeRBLX
local Workspace = game:GetService("Workspace")
local PhysicsService = game:GetService("PhysicsService")
local CollectionService = game:GetService("CollectionService")

Workspace.Gravity = 196.2
Workspace.FallenPartsDestroyHeight = -500

PhysicsService:RegisterCollisionGroup("Characters")
PhysicsService:RegisterCollisionGroup("Projectiles")
PhysicsService:CollisionGroupSetCollidable("Characters", "Projectiles", false)

local baseplate = Instance.new("Part", Workspace)
baseplate.Name = "Baseplate"
baseplate.Anchored = true
baseplate.Size = Vector3.new(512, 20, 512)
baseplate.Position = Vector3.new(0, -10, 0)
CollectionService:AddTag(baseplate, "StaticWorldGeometry")

print("PhysicsConfigurator initialized successfully")
return Workspace.Gravity
