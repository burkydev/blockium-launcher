package com.modrinth.theseus.agent.transformers;

import java.util.ArrayList;
import java.util.List;
import org.objectweb.asm.Opcodes;
import org.objectweb.asm.Type;
import org.objectweb.asm.tree.AbstractInsnNode;
import org.objectweb.asm.tree.ClassNode;
import org.objectweb.asm.tree.FrameNode;
import org.objectweb.asm.tree.InsnList;
import org.objectweb.asm.tree.InsnNode;
import org.objectweb.asm.tree.JumpInsnNode;
import org.objectweb.asm.tree.LabelNode;
import org.objectweb.asm.tree.LdcInsnNode;
import org.objectweb.asm.tree.MethodInsnNode;
import org.objectweb.asm.tree.MethodNode;
import org.objectweb.asm.tree.TryCatchBlockNode;
import org.objectweb.asm.tree.TypeInsnNode;
import org.objectweb.asm.tree.VarInsnNode;

/**
 * Appends the Blockium buttons to Minecraft's in-game pause menu.
 *
 * <p>The pause screen is {@code net/minecraft/class_433} (GameMenuScreen) in every obfuscated
 * release and its widget setup is {@code method_20543}. Both names are stable from 1.20 through at
 * least 1.21.11. Old, non-obfuscated versions have no such class, so this never runs there.
 *
 * <p>The injected code only refers to {@code java.*} types and reaches the menu builder through
 * reflection. A direct call to our own class would have to be resolved by Fabric's isolated class
 * loader, which can fail and take the pause screen down with it. Any failure is swallowed so the
 * vanilla menu always keeps working.
 */
public final class BlockiumMenuTransformer extends ClassNodeTransformer {
    public static final String GAME_MENU_SCREEN = "net/minecraft/class_433";
    private static final String INIT_WIDGETS = "method_20543";
    private static final String INIT_WIDGETS_DESC = "()V";

    private static final String BLOCKIUM_MENU_CLASS = "com.modrinth.theseus.agent.BlockiumMenu";
    private static final String INSTALL_METHOD = "install";
    private static final String CLASS_LOADER = "java/lang/ClassLoader";
    private static final String CLASS = "java/lang/Class";
    private static final String METHOD = "java/lang/reflect/Method";
    private static final String OBJECT = "java/lang/Object";
    private static final String THROWABLE = "java/lang/Throwable";

    @Override
    protected boolean transform(ClassNode classNode) {
        final MethodNode initWidgets = findInitWidgets(classNode);
        if (initWidgets == null) {
            return false;
        }
        final AbstractInsnNode lastReturn = findLastReturn(initWidgets);
        if (lastReturn == null) {
            return false;
        }

        initWidgets.instructions.insertBefore(lastReturn, buildCall(initWidgets));
        return true;
    }

    /**
     * Emits {@code BlockiumMenu.install(this)} as a reflective call wrapped in a catch-all handler.
     */
    private static InsnList buildCall(MethodNode initWidgets) {
        final LabelNode start = new LabelNode();
        final LabelNode end = new LabelNode();
        final LabelNode handler = new LabelNode();
        final LabelNode after = new LabelNode();

        final InsnList code = new InsnList();
        code.add(start);
        code.add(new MethodInsnNode(
                Opcodes.INVOKESTATIC, CLASS_LOADER, "getSystemClassLoader", "()Ljava/lang/ClassLoader;", false));
        code.add(new LdcInsnNode(BLOCKIUM_MENU_CLASS));
        code.add(new MethodInsnNode(
                Opcodes.INVOKEVIRTUAL, CLASS_LOADER, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", false));
        code.add(new LdcInsnNode(INSTALL_METHOD));
        code.add(new InsnNode(Opcodes.ICONST_1));
        code.add(new TypeInsnNode(Opcodes.ANEWARRAY, CLASS));
        code.add(new InsnNode(Opcodes.DUP));
        code.add(new InsnNode(Opcodes.ICONST_0));
        code.add(new LdcInsnNode(Type.getObjectType(OBJECT)));
        code.add(new InsnNode(Opcodes.AASTORE));
        code.add(new MethodInsnNode(
                Opcodes.INVOKEVIRTUAL,
                CLASS,
                "getMethod",
                "(Ljava/lang/String;[Ljava/lang/Class;)Ljava/lang/reflect/Method;",
                false));
        code.add(new InsnNode(Opcodes.ICONST_1));
        code.add(new TypeInsnNode(Opcodes.ANEWARRAY, OBJECT));
        code.add(new InsnNode(Opcodes.DUP));
        code.add(new InsnNode(Opcodes.ICONST_0));
        code.add(new VarInsnNode(Opcodes.ALOAD, 0));
        code.add(new InsnNode(Opcodes.AASTORE));
        // install is static, so Method.invoke takes a null receiver.
        code.add(new InsnNode(Opcodes.ACONST_NULL));
        code.add(new InsnNode(Opcodes.SWAP));
        code.add(new MethodInsnNode(
                Opcodes.INVOKEVIRTUAL,
                METHOD,
                "invoke",
                "(Ljava/lang/Object;[Ljava/lang/Object;)Ljava/lang/Object;",
                false));
        code.add(new InsnNode(Opcodes.POP));
        code.add(end);
        code.add(new JumpInsnNode(Opcodes.GOTO, after));
        code.add(handler);
        code.add(new FrameNode(Opcodes.F_SAME1, 0, null, 1, new Object[] {THROWABLE}));
        code.add(new InsnNode(Opcodes.POP));
        code.add(after);
        code.add(new FrameNode(Opcodes.F_SAME, 0, null, 0, null));

        initWidgets.tryCatchBlocks.add(new TryCatchBlockNode(start, end, handler, THROWABLE));
        return code;
    }

    private static MethodNode findInitWidgets(ClassNode classNode) {
        for (final MethodNode method : classNode.methods) {
            if (method.name.equals(INIT_WIDGETS) && method.desc.equals(INIT_WIDGETS_DESC)) {
                return method;
            }
        }
        return null;
    }

    private static AbstractInsnNode findLastReturn(MethodNode method) {
        final List<AbstractInsnNode> returns = new ArrayList<>();
        for (final AbstractInsnNode instruction : method.instructions) {
            if (instruction.getOpcode() == Opcodes.RETURN) {
                returns.add(instruction);
            }
        }
        return returns.isEmpty() ? null : returns.get(returns.size() - 1);
    }
}
