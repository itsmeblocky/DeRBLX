--!strict
--[[
    RobloxStudioPhysicsProbe.server.lua
    Place this Script in ServerScriptService in Roblox Studio and click Run (F8) or Play (F5).
    It executes a deterministic suite of 8 physics experiments inside Roblox Studio's native
    PGS physics engine and prints both a readable summary and a JSON calibration report
    (delimited by DERBLX_PHYSICS_REPORT_JSON_BEGIN / END) for 1:1 Rust physics verification.
]]

local Workspace = game:GetService("Workspace")
local RunService = game:GetService("RunService")
local HttpService = game:GetService("HttpService")
local PhysicsService = game:GetService("PhysicsService")

local function round(n: number, decimals: number?): number
    local mult = 10 ^ (decimals or 5)
    return math.floor(n * mult + 0.5) / mult
end

local function vec3ToTable(v: Vector3): { [string]: number }
    return {
        x = round(v.X, 5),
        y = round(v.Y, 5),
        z = round(v.Z, 5),
    }
end

local function waitPhysicsSteps(count: number): (number, { number })
    local totalDt = 0
    local dts = table.create(count)
    for i = 1, count do
        local dt = RunService.PostSimulation:Wait()
        totalDt += dt
        dts[i] = round(dt, 6)
    end
    return round(totalDt, 6), dts
end

local testFolder = Instance.new("Folder")
testFolder.Name = "DeRBLX_PhysicsProbe_Workspace"
testFolder.Parent = Workspace

local function makePart(
    name: string,
    size: Vector3,
    cframe: CFrame,
    anchored: boolean,
    shape: Enum.PartType?,
    material: Enum.Material?,
    customProps: PhysicalProperties?
): Part
    local p = Instance.new("Part")
    p.Name = name
    p.Shape = shape or Enum.PartType.Block
    p.Material = material or Enum.Material.Plastic
    p.Size = size
    p.CFrame = cframe
    p.Anchored = anchored
    p.CanCollide = true
    p.CanTouch = true
    p.CanQuery = true
    p.TopSurface = Enum.SurfaceType.Smooth
    p.BottomSurface = Enum.SurfaceType.Smooth
    if customProps then
        p.CustomPhysicalProperties = customProps
    end
    p.Parent = testFolder
    return p
end

print("[DeRBLX Physics Probe] Starting 1:1 Roblox Studio physics benchmark suite...")
waitPhysicsSteps(5)

local report: { [string]: any } = {
    schemaVersion = 1,
    engine = "RobloxStudioPGS",
    environment = {
        gravity = round(Workspace.Gravity, 5),
        fallenPartsDestroyHeight = round(Workspace.FallenPartsDestroyHeight, 5),
        airDensity = round(Workspace.AirDensity, 6),
        globalWind = vec3ToTable(Workspace.GlobalWind),
        realPhysicsFps = round(Workspace:GetRealPhysicsFPS(), 3),
    },
    materials = {},
    shapesMassAndInertia = {},
    freeFallTrajectory = {},
    restitutionTests = {},
    frictionSlidingTests = {},
    impulseAndTorqueTests = {},
    collisionMomentumTests = {},
    inclinedPlaneTests = {},
    springConstraintTests = {},
}

-- ============================================================================
-- TEST 1: Material PhysicalProperties Table & Shape Mass / Volume
-- ============================================================================
print("[DeRBLX Physics Probe] Running Test 1: Material PhysicalProperties & Shape Masses...")
for _, mat in ipairs(Enum.Material:GetEnumItems()) do
    local ok, pp = pcall(function()
        return PhysicalProperties.new(mat)
    end)
    if ok and pp then
        report.materials[mat.Name] = {
            density = round(pp.Density, 5),
            friction = round(pp.Friction, 5),
            elasticity = round(pp.Elasticity, 5),
            frictionWeight = round(pp.FrictionWeight, 5),
            elasticityWeight = round(pp.ElasticityWeight, 5),
        }
    end
end

local shapesToTest = {
    Enum.PartType.Block,
    Enum.PartType.Ball,
    Enum.PartType.Cylinder,
    Enum.PartType.Wedge,
    Enum.PartType.CornerWedge,
}

for idx, shapeEnum in ipairs(shapesToTest) do
    local p = makePart(
        "ShapeProbe_" .. shapeEnum.Name,
        Vector3.new(4, 2, 6),
        CFrame.new(idx * 20, 500, 0),
        true,
        shapeEnum,
        Enum.Material.Plastic,
        PhysicalProperties.new(1.0, 0.3, 0.5, 1.0, 1.0)
    )
    report.shapesMassAndInertia[shapeEnum.Name] = {
        size = vec3ToTable(p.Size),
        density = 1.0,
        mass = round(p.Mass, 5),
        assemblyMass = round(p.AssemblyMass, 5),
        centerOfMass = vec3ToTable(p.AssemblyCenterOfMass),
    }
    p:Destroy()
end

-- ============================================================================
-- TEST 2: Free-Fall Kinematics (Frame-by-Frame Position & Velocity)
-- ============================================================================
print("[DeRBLX Physics Probe] Running Test 2: Free-Fall Kinematics...")
do
    local dropOrigin = Vector3.new(0, 500, 0)
    local ball = makePart(
        "FreeFallPart",
        Vector3.new(2, 2, 2),
        CFrame.new(dropOrigin),
        false,
        Enum.PartType.Block,
        Enum.Material.Plastic,
        PhysicalProperties.new(1.0, 0.0, 0.0, 1.0, 1.0)
    )
    local samples = {}
    local elapsed = 0
    for step = 1, 30 do
        local dt = RunService.PostSimulation:Wait()
        elapsed += dt
        if step % 2 == 0 or step == 1 then
            table.insert(samples, {
                step = step,
                t = round(elapsed, 5),
                dt = round(dt, 6),
                posY = round(ball.Position.Y, 5),
                velY = round(ball.AssemblyLinearVelocity.Y, 5),
            })
        end
    end
    report.freeFallTrajectory = {
        initialY = dropOrigin.Y,
        gravity = round(Workspace.Gravity, 5),
        samples = samples,
    }
    ball:Destroy()
end

-- ============================================================================
-- TEST 3: Restitution & Weighted Elasticity Combining
-- ============================================================================
print("[DeRBLX Physics Probe] Running Test 3: Restitution & Weighted Elasticity...")
do
    local bounceCases = {
        { name = "PureElastic_1.0_on_1.0", e1 = 1.0, w1 = 1.0, e2 = 1.0, w2 = 1.0, dropHeight = 20 },
        { name = "HalfElastic_0.5_on_0.5", e1 = 0.5, w1 = 1.0, e2 = 0.5, w2 = 1.0, dropHeight = 20 },
        { name = "Weighted_0.8w1_on_0.2w3", e1 = 0.8, w1 = 1.0, e2 = 0.2, w2 = 3.0, dropHeight = 20 },
        { name = "Inelastic_0.0_on_0.0", e1 = 0.0, w1 = 1.0, e2 = 0.0, w2 = 1.0, dropHeight = 20 },
        { name = "LowVelocityCutoff", e1 = 0.8, w1 = 1.0, e2 = 0.8, w2 = 1.0, dropHeight = 0.05 },
    }

    for idx, tc in ipairs(bounceCases) do
        local xOffset = idx * 40
        local floor = makePart(
            "BounceFloor_" .. tc.name,
            Vector3.new(20, 4, 20),
            CFrame.new(xOffset, 100, 0),
            true,
            Enum.PartType.Block,
            Enum.Material.SmoothPlastic,
            PhysicalProperties.new(1.0, 0.0, tc.e2, 1.0, tc.w2)
        )
        -- Floor top is at Y = 102; part half-height is 1, so resting center Y = 103
        local startY = 103 + tc.dropHeight
        local falling = makePart(
            "BounceProbe_" .. tc.name,
            Vector3.new(2, 2, 2),
            CFrame.new(xOffset, startY, 0),
            false,
            Enum.PartType.Ball,
            Enum.Material.SmoothPlastic,
            PhysicalProperties.new(1.0, 0.0, tc.e1, 1.0, tc.w1)
        )

        local minPreImpactVelY = 0
        local maxPostImpactVelY = 0
        local apexAfterBounceY = 103
        local bounced = false

        for _ = 1, 90 do
            RunService.PostSimulation:Wait()
            local vy = falling.AssemblyLinearVelocity.Y
            local py = falling.Position.Y
            if not bounced then
                if vy < minPreImpactVelY then
                    minPreImpactVelY = vy
                end
                if minPreImpactVelY < -0.5 and vy > 0 then
                    bounced = true
                    maxPostImpactVelY = vy
                    apexAfterBounceY = py
                end
            else
                if vy > maxPostImpactVelY then
                    maxPostImpactVelY = vy
                end
                if py > apexAfterBounceY then
                    apexAfterBounceY = py
                end
            end
        end

        local expectedCombinedE = (tc.e1 * tc.w1 + tc.e2 * tc.w2) / (tc.w1 + tc.w2)
        local measuredRestitution = 0
        if math.abs(minPreImpactVelY) > 1e-4 then
            measuredRestitution = maxPostImpactVelY / math.abs(minPreImpactVelY)
        end

        table.insert(report.restitutionTests, {
            name = tc.name,
            e1 = tc.e1,
            w1 = tc.w1,
            e2 = tc.e2,
            w2 = tc.w2,
            dropHeight = tc.dropHeight,
            expectedCombinedElasticity = round(expectedCombinedE, 5),
            minPreImpactVelY = round(minPreImpactVelY, 5),
            maxPostImpactVelY = round(maxPostImpactVelY, 5),
            measuredRestitutionRatio = round(measuredRestitution, 5),
            reboundHeight = round(apexAfterBounceY - 103, 5),
        })

        falling:Destroy()
        floor:Destroy()
    end
end

-- ============================================================================
-- TEST 4: Coulomb Sliding Friction & Weighted Friction Combining
-- ============================================================================
print("[DeRBLX Physics Probe] Running Test 4: Sliding Friction & Deceleration...")
do
    local frictionCases = {
        { name = "Ice_0.02", f1 = 0.02, fw1 = 1.0, f2 = 0.02, fw2 = 1.0, initVx = 30 },
        { name = "Plastic_0.3", f1 = 0.3, fw1 = 1.0, f2 = 0.3, fw2 = 1.0, initVx = 30 },
        { name = "Weighted_0.2w1_on_0.8w3", f1 = 0.2, fw1 = 1.0, f2 = 0.8, fw2 = 3.0, initVx = 30 },
        { name = "HighFriction_0.9", f1 = 0.9, fw1 = 1.0, f2 = 0.9, fw2 = 1.0, initVx = 30 },
    }

    for idx, fc in ipairs(frictionCases) do
        local zOffset = idx * 40 + 100
        local track = makePart(
            "FrictionTrack_" .. fc.name,
            Vector3.new(400, 4, 20),
            CFrame.new(0, 100, zOffset),
            true,
            Enum.PartType.Block,
            Enum.Material.SmoothPlastic,
            PhysicalProperties.new(1.0, fc.f2, 0.0, fc.fw2, 100.0)
        )
        local slider = makePart(
            "Slider_" .. fc.name,
            Vector3.new(2, 2, 2),
            CFrame.new(-100, 103, zOffset),
            false,
            Enum.PartType.Block,
            Enum.Material.SmoothPlastic,
            PhysicalProperties.new(1.0, fc.f1, 0.0, fc.fw1, 100.0)
        )
        -- Let it settle on track for 5 frames, then launch horizontally
        waitPhysicsSteps(5)
        local startX = slider.Position.X
        slider.AssemblyLinearVelocity = Vector3.new(fc.initVx, 0, 0)

        local samples = {}
        local elapsed = 0
        for step = 1, 60 do
            local dt = RunService.PostSimulation:Wait()
            elapsed += dt
            if step == 1 or step == 5 or step == 10 or step == 20 or step == 30 or step == 60 then
                table.insert(samples, {
                    step = step,
                    t = round(elapsed, 5),
                    dx = round(slider.Position.X - startX, 5),
                    vx = round(slider.AssemblyLinearVelocity.X, 5),
                })
            end
        end

        local expectedMu = (fc.f1 * fc.fw1 + fc.f2 * fc.fw2) / (fc.fw1 + fc.fw2)
        table.insert(report.frictionSlidingTests, {
            name = fc.name,
            f1 = fc.f1,
            fw1 = fc.fw1,
            f2 = fc.f2,
            fw2 = fc.fw2,
            expectedCombinedFriction = round(expectedMu, 5),
            initialVx = fc.initVx,
            totalSlideDistance = round(slider.Position.X - startX, 5),
            finalVx = round(slider.AssemblyLinearVelocity.X, 5),
            samples = samples,
        })

        slider:Destroy()
        track:Destroy()
    end
end

-- ============================================================================
-- TEST 5: Impulse, Angular Impulse, and Off-Center Torque (Inertia Tensor)
-- ============================================================================
print("[DeRBLX Physics Probe] Running Test 5: Impulses & Inertia Tensor Response...")
do
    local body = makePart(
        "ImpulseBody",
        Vector3.new(4, 2, 8),
        CFrame.new(0, 800, 200),
        false,
        Enum.PartType.Block,
        Enum.Material.Plastic,
        PhysicalProperties.new(1.0, 0.3, 0.5, 1.0, 1.0)
    )
    -- Counteract gravity with a VectorForce so we measure pure impulse response
    local att = Instance.new("Attachment")
    att.Parent = body
    local antiGrav = Instance.new("VectorForce")
    antiGrav.Attachment0 = att
    antiGrav.RelativeTo = Enum.ActuatorRelativeTo.World
    antiGrav.Force = Vector3.new(0, body.AssemblyMass * Workspace.Gravity, 0)
    antiGrav.Parent = body

    waitPhysicsSteps(2)
    body.AssemblyLinearVelocity = Vector3.zero
    body.AssemblyAngularVelocity = Vector3.zero

    local linearJ = Vector3.new(320, 0, -160)
    local angularJ = Vector3.new(64, 128, 96)
    body:ApplyImpulse(linearJ)
    body:ApplyAngularImpulse(angularJ)

    RunService.PostSimulation:Wait()
    local velAfterLinear = body.AssemblyLinearVelocity
    local angVelAfterAngular = body.AssemblyAngularVelocity

    -- Reset and test ApplyImpulseAtPosition (lever arm offset (0, 0, 3))
    body.CFrame = CFrame.new(0, 800, 200)
    body.AssemblyLinearVelocity = Vector3.zero
    body.AssemblyAngularVelocity = Vector3.zero
    RunService.PostSimulation:Wait()

    local offsetWorldPos = body.Position + Vector3.new(0, 0, 3)
    local eccentricImpulse = Vector3.new(200, 0, 0)
    body:ApplyImpulseAtPosition(eccentricImpulse, offsetWorldPos)
    RunService.PostSimulation:Wait()

    report.impulseAndTorqueTests = {
        size = vec3ToTable(body.Size),
        mass = round(body.AssemblyMass, 5),
        appliedLinearImpulse = vec3ToTable(linearJ),
        resultingLinearVelocity = vec3ToTable(velAfterLinear),
        appliedAngularImpulse = vec3ToTable(angularJ),
        resultingAngularVelocity = vec3ToTable(angVelAfterAngular),
        eccentricImpulse = {
            impulse = vec3ToTable(eccentricImpulse),
            leverArm = vec3ToTable(Vector3.new(0, 0, 3)),
            resultingLinearVelocity = vec3ToTable(body.AssemblyLinearVelocity),
            resultingAngularVelocity = vec3ToTable(body.AssemblyAngularVelocity),
        },
    }

    body:Destroy()
end

-- ============================================================================
-- TEST 6: Part-on-Part 1D Elastic & Partially Elastic Collision Momentum
-- ============================================================================
print("[DeRBLX Physics Probe] Running Test 6: Part-on-Part Collision Momentum...")
do
    local track = makePart(
        "CollisionTrack",
        Vector3.new(200, 4, 20),
        CFrame.new(0, 100, 400),
        true,
        Enum.PartType.Block,
        Enum.Material.SmoothPlastic,
        PhysicalProperties.new(1.0, 0.0, 0.0, 1.0, 100.0)
    )
    local pA = makePart(
        "ColliderA",
        Vector3.new(4, 4, 4),
        CFrame.new(-15, 104, 400),
        false,
        Enum.PartType.Ball,
        Enum.Material.SmoothPlastic,
        PhysicalProperties.new(1.0, 0.0, 0.8, 1.0, 1.0)
    )
    local pB = makePart(
        "ColliderB",
        Vector3.new(4, 4, 4),
        CFrame.new(0, 104, 400),
        false,
        Enum.PartType.Ball,
        Enum.Material.SmoothPlastic,
        PhysicalProperties.new(2.0, 0.0, 0.8, 1.0, 1.0)
    )
    waitPhysicsSteps(3)
    pA.AssemblyLinearVelocity = Vector3.new(40, 0, 0)
    pB.AssemblyLinearVelocity = Vector3.zero

    for _ = 1, 30 do
        RunService.PostSimulation:Wait()
        if pB.AssemblyLinearVelocity.X > 5 then
            break
        end
    end
    RunService.PostSimulation:Wait()

    report.collisionMomentumTests = {
        massA = round(pA.AssemblyMass, 5),
        massB = round(pB.AssemblyMass, 5),
        initialVelAX = 40,
        initialVelBX = 0,
        elasticity = 0.8,
        postCollisionVelAX = round(pA.AssemblyLinearVelocity.X, 5),
        postCollisionVelBX = round(pB.AssemblyLinearVelocity.X, 5),
    }

    pA:Destroy()
    pB:Destroy()
    track:Destroy()
end

-- ============================================================================
-- TEST 7: Inclined Plane (30 deg Ramp) Slip vs Hold
-- ============================================================================
print("[DeRBLX Physics Probe] Running Test 7: Inclined Plane (30 deg)...")
do
    local rampAngleDeg = 30
    local rampCF = CFrame.new(0, 150, 500) * CFrame.Angles(0, 0, math.rad(rampAngleDeg))
    local ramp = makePart(
        "InclineRamp",
        Vector3.new(60, 2, 20),
        rampCF,
        true,
        Enum.PartType.Block,
        Enum.Material.SmoothPlastic,
        PhysicalProperties.new(1.0, 0.1, 0.0, 1.0, 1.0)
    )
    local blockCF = rampCF * CFrame.new(15, 2.05, 0)
    local block = makePart(
        "RampBlock",
        Vector3.new(2, 2, 2),
        blockCF,
        false,
        Enum.PartType.Block,
        Enum.Material.SmoothPlastic,
        PhysicalProperties.new(1.0, 0.1, 0.0, 1.0, 1.0)
    )
    local startPos = block.Position
    local elapsed = waitPhysicsSteps(45)

    report.inclinedPlaneTests = {
        angleDegrees = rampAngleDeg,
        combinedFriction = 0.1,
        durationSeconds = elapsed,
        displacementDistance = round((block.Position - startPos).Magnitude, 5),
        finalSpeed = round(block.AssemblyLinearVelocity.Magnitude, 5),
    }

    block:Destroy()
    ramp:Destroy()
end

-- ============================================================================
-- TEST 8: SpringConstraint Harmonic Oscillator
-- ============================================================================
print("[DeRBLX Physics Probe] Running Test 8: SpringConstraint Dynamics...")
do
    local anchor = makePart(
        "SpringAnchor",
        Vector3.new(2, 2, 2),
        CFrame.new(0, 300, 600),
        true
    )
    local bob = makePart(
        "SpringBob",
        Vector3.new(2, 2, 2),
        CFrame.new(0, 285, 600),
        false,
        Enum.PartType.Ball,
        Enum.Material.Plastic,
        PhysicalProperties.new(1.0, 0.0, 0.0, 1.0, 1.0)
    )
    local a0 = Instance.new("Attachment")
    a0.Parent = anchor
    local a1 = Instance.new("Attachment")
    a1.Parent = bob

    local spring = Instance.new("SpringConstraint")
    spring.Attachment0 = a0
    spring.Attachment1 = a1
    spring.FreeLength = 10
    spring.Stiffness = 500
    spring.Damping = 10
    spring.Parent = anchor

    local samples = {}
    local elapsed = 0
    for step = 1, 60 do
        local dt = RunService.PostSimulation:Wait()
        elapsed += dt
        if step % 10 == 0 then
            table.insert(samples, {
                step = step,
                t = round(elapsed, 5),
                length = round(spring.CurrentLength, 5),
                bobY = round(bob.Position.Y, 5),
                velY = round(bob.AssemblyLinearVelocity.Y, 5),
            })
        end
    end

    report.springConstraintTests = {
        freeLength = spring.FreeLength,
        stiffness = spring.Stiffness,
        damping = spring.Damping,
        bobMass = round(bob.AssemblyMass, 5),
        samples = samples,
    }

    bob:Destroy()
    anchor:Destroy()
end

testFolder:Destroy()

local jsonReport = HttpService:JSONEncode(report)
print("================================================================================")
print("[DeRBLX Physics Probe] Completed all 8 physics test suites!")
print("Gravity:", report.environment.gravity, "| Physics FPS:", report.environment.realPhysicsFps)
print("Copy everything between BEGIN and END below to calibrate/verify 1:1 physics:")
print("=== DERBLX_PHYSICS_REPORT_JSON_BEGIN ===")
print(jsonReport)
print("=== DERBLX_PHYSICS_REPORT_JSON_END ===")
