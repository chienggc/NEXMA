import { EngineConnection } from "@nexma/core";

async function main() {
  console.log("\n  NEXMA Mock Demo — TypeScript SDK → Rust Engine → Mock Adapter\n");

  const conn = new EngineConnection({
    platform: "mock",
  });

  try {
    console.log("  [1] Starting engine (nexma serve --platform mock)...");
    const sessionId = await conn.start();
    console.log(`  [1] ✓ Session: ${sessionId}\n`);

    console.log("  [2] Launching mock app...");
    await conn.send("launchApp", { appId: "com.example.demo" });
    console.log("  [2] ✓ App launched\n");

    console.log('  [3] Finding "Welcome" text...');
    const welcome = (await conn.send("findElement", {
      strategy: "text",
      value: "Welcome",
    })) as { elementId: string; text: string; visible: boolean };
    console.log(`  [3] ✓ Found: "${welcome.text}" (visible: ${welcome.visible})\n`);

    console.log("  [4] Finding username field (testId: username-input)...");
    const username = (await conn.send("findElement", {
      strategy: "testId",
      value: "username-input",
    })) as { elementId: string; label: string; role: string };
    console.log(`  [4] ✓ Found: label="${username.label}" role="${username.role}"\n`);

    console.log("  [5] Typing into username field...");
    await conn.send("fill", {
      elementId: username.elementId,
      text: "testuser",
    });
    console.log("  [5] ✓ Filled 'testuser'\n");

    console.log("  [6] Finding and tapping Sign In button...");
    const loginBtn = (await conn.send("findElement", {
      strategy: "testId",
      value: "login-btn",
    })) as { elementId: string; text: string };
    await conn.send("tap", { elementId: loginBtn.elementId });
    console.log(`  [6] ✓ Tapped "${loginBtn.text}"\n`);

    console.log("  [7] Getting UI hierarchy...");
    const hierarchy = (await conn.send("getHierarchy", {})) as {
      root: { children: { role: string; text: string; test_id: string }[] };
    };
    console.log(`  [7] ✓ Hierarchy has ${hierarchy.root.children.length} elements\n`);

    console.log("  [8] Taking screenshot...");
    const shot = (await conn.send("screenshot", {})) as {
      format: string;
      size: number;
    };
    console.log(`  [8] ✓ Screenshot: ${shot.format}, ${shot.size} bytes\n`);

    console.log("  ✅ All 8 steps passed! NEXMA pipeline is working.\n");
  } catch (err) {
    console.error("  ❌ Error:", err);
    process.exitCode = 1;
  } finally {
    await conn.stop();
  }
}

main();
