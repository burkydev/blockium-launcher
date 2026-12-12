package com.modrinth.theseus.agent;

import java.lang.reflect.Field;
import java.lang.reflect.InvocationHandler;
import java.lang.reflect.Method;
import java.lang.reflect.Proxy;
import java.net.URI;

/**
 * Adds the Blockium buttons to Minecraft's in-game pause menu.
 *
 * <p>Everything goes through reflection: this JAR is built without Minecraft on the compile
 * classpath, and the game runs its own class loader. Nothing here may throw in a way that reaches
 * the game, because a broken button must never break the pause screen.
 */
public final class BlockiumMenu {
    private static final String SITE_URL = "https://blockium-web.pages.dev";
    private static final String SUPPORT_URL = "https://discord.gg/pzB6xfGWMA";
    /** "Yakında !" written with an escape so the class file stays encoding independent. */
    private static final String COMING_SOON = "Yak\u0131nda !";

    private static final String SCREEN_WIDTH_FIELD = "field_22789";
    private static final String SCREEN_HEIGHT_FIELD = "field_22790";

    private static final int BUTTON_WIDTH = 120;
    private static final int BUTTON_HEIGHT = 20;
    private static final int BUTTON_GAP = 4;
    private static final int MIN_BUTTON_WIDTH = 60;
    private static final int EDGE_MARGIN = 8;
    private static final int BOTTOM_MARGIN = 6;

    private static boolean failureLogged;

    private BlockiumMenu() {}

    /** Called from the transformed pause screen once its own widgets are built. */
    public static void install(Object screen) {
        try {
            installButtons(screen);
        } catch (Throwable error) {
            logFailure("could not add the pause menu buttons", error);
        }
    }

    private static void installButtons(Object screen) throws Exception {
        final ClassLoader loader = screen.getClass().getClassLoader();
        final Class<?> textClass = loadClass(loader, "net.minecraft.class_2561");
        final Method literal = textClass.getMethod("method_43470", String.class);
        final Class<?> buttonClass = loadClass(loader, "net.minecraft.class_4185");
        final Class<?> pressActionClass = loadClass(loader, "net.minecraft.class_4185$class_4241");
        final Method builder = buttonClass.getMethod("method_46430", textClass, pressActionClass);

        final int screenWidth = readIntField(screen, SCREEN_WIDTH_FIELD);
        final int screenHeight = readIntField(screen, SCREEN_HEIGHT_FIELD);

        final int buttonWidth = resolveButtonWidth(screenWidth);
        final int totalWidth = buttonWidth * 3 + BUTTON_GAP * 2;
        int x = Math.max(EDGE_MARGIN, (screenWidth - totalWidth) / 2);
        final int y = Math.max(0, screenHeight - BUTTON_HEIGHT - BOTTOM_MARGIN);

        addButton(screen, builder, literal, pressActionClass, "Blockium", x, y, buttonWidth, (button) -> {
            openUrl(loader, SITE_URL);
        });
        x += buttonWidth + BUTTON_GAP;

        addButton(
                screen,
                builder,
                literal,
                pressActionClass,
                "Blockium Settings",
                x,
                y,
                buttonWidth,
                (button) -> setMessage(button, literal.invoke(null, COMING_SOON)));
        x += buttonWidth + BUTTON_GAP;

        addButton(
                screen,
                builder,
                literal,
                pressActionClass,
                "Blockium Support",
                x,
                y,
                buttonWidth,
                (button) -> openUrl(loader, SUPPORT_URL));
    }

    /** Shrinks the buttons on narrow windows so they never leave the screen. */
    private static int resolveButtonWidth(int screenWidth) {
        final int available = screenWidth - EDGE_MARGIN * 2;
        if (BUTTON_WIDTH * 3 + BUTTON_GAP * 2 <= available) {
            return BUTTON_WIDTH;
        }
        return Math.max(MIN_BUTTON_WIDTH, (available - BUTTON_GAP * 2) / 3);
    }

    private interface PressHandler {
        void onPress(Object button) throws Exception;
    }

    private static Object addButton(
            Object screen,
            Method builder,
            Method literal,
            Class<?> pressActionClass,
            String label,
            int x,
            int y,
            int width,
            PressHandler action)
            throws Exception {
        final Object text = literal.invoke(null, label);
        // Proxy also receives equals/hashCode/toString, so only onPress may trigger the action.
        final InvocationHandler proxyHandler = (proxy, method, args) -> {
            if (!"onPress".equals(method.getName())) {
                return defaultProxyValue(method);
            }
            final Object pressed = args == null || args.length == 0 ? null : args[0];
            try {
                action.onPress(pressed);
            } catch (Throwable error) {
                logFailure("pause menu button \"" + label + "\" failed", error);
            }
            return null;
        };
        final Object pressAction = Proxy.newProxyInstance(
                pressActionClass.getClassLoader(), new Class<?>[] {pressActionClass}, proxyHandler);

        Object buttonBuilder = builder.invoke(null, text, pressAction);
        buttonBuilder =
                buttonBuilder.getClass().getMethod("method_46432", int.class).invoke(buttonBuilder, width);
        buttonBuilder = buttonBuilder
                .getClass()
                .getMethod("method_46433", int.class, int.class)
                .invoke(buttonBuilder, x, y);
        final Object button = buttonBuilder.getClass().getMethod("method_46431").invoke(buttonBuilder);

        final Method addDrawableChild = findMethod(screen.getClass(), "method_37063", 1);
        if (addDrawableChild == null) {
            throw new IllegalStateException("this game version has no addDrawableChild");
        }
        addDrawableChild.setAccessible(true);
        addDrawableChild.invoke(screen, button);
        return button;
    }

    private static Object defaultProxyValue(Method method) {
        if ("hashCode".equals(method.getName())) {
            return System.identityHashCode(method);
        }
        if ("equals".equals(method.getName())) {
            return false;
        }
        if ("toString".equals(method.getName())) {
            return "BlockiumButtonAction";
        }
        return null;
    }

    private static void setMessage(Object button, Object text) throws Exception {
        if (button == null || text == null) {
            return;
        }
        final Method setMessage = findMethod(button.getClass(), "method_25355", 1);
        if (setMessage == null) {
            return;
        }
        setMessage.setAccessible(true);
        setMessage.invoke(button, text);
    }

    private static void openUrl(ClassLoader loader, String url) {
        try {
            final Class<?> utilClass = loadClass(loader, "net.minecraft.class_156");
            final Object operatingSystem = utilClass.getMethod("method_668").invoke(null);
            final Method open = findMethod(operatingSystem.getClass(), "method_673", 1);
            if (open == null) {
                return;
            }
            open.setAccessible(true);
            open.invoke(operatingSystem, URI.create(url));
        } catch (Throwable error) {
            logFailure("could not open " + url, error);
        }
    }

    private static Class<?> loadClass(ClassLoader loader, String name) throws ClassNotFoundException {
        final ClassLoader target = loader == null ? BlockiumMenu.class.getClassLoader() : loader;
        return Class.forName(name, false, target);
    }

    private static int readIntField(Object target, String name) throws Exception {
        for (Class<?> type = target.getClass(); type != null; type = type.getSuperclass()) {
            try {
                final Field field = type.getDeclaredField(name);
                field.setAccessible(true);
                return field.getInt(target);
            } catch (NoSuchFieldException ignored) {
                // The field lives on a parent screen class.
            }
        }
        throw new NoSuchFieldException(name);
    }

    private static Method findMethod(Class<?> type, String name, int parameterCount) {
        for (Class<?> current = type; current != null; current = current.getSuperclass()) {
            for (final Method method : current.getDeclaredMethods()) {
                if (method.getName().equals(name) && method.getParameterCount() == parameterCount) {
                    return method;
                }
            }
        }
        return null;
    }

    private static void logFailure(String message, Throwable error) {
        if (failureLogged) {
            return;
        }
        failureLogged = true;
        System.err.println("[Blockium] " + message + ": " + error);
    }
}
