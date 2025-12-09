// Import Bevy's core functionality
use bevy::prelude::*;
// Import window-specific types for configuring resolution and primary window
use bevy::window::{WindowResolution, PrimaryWindow};
// Import WinitWindows to access the underlying winit window handles
use bevy::winit::WinitWindows;

fn main() {
    App::new()
        // Add all default Bevy plugins (rendering, input, windowing, etc.)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            // Configure the primary (main) window
            primary_window: Some(Window {
                // Set the window title that appears in the title bar
                title: "Blurred Background".into(),
                // Set window size to 800x600 pixels
                resolution: WindowResolution::new(800.0, 600.0),
                // Enable transparency - this allows the window to show through where nothing is drawn
                transparent: true,
                // Use default values for all other window settings
                ..default()
            }),
            // Use default values for other WindowPlugin settings
            ..default()
        }))
        // Set the clear color to fully transparent (RGBA: 0,0,0,0)
        // This makes the window background transparent so the blur effect shows through
        .insert_resource(ClearColor(Color::srgba(0.0, 0.0, 0.0, 0.0)))
        // Run the setup function once at startup
        .add_systems(Startup, setup)
        // Run the blur effect application once at startup (macOS only)
        .add_systems(Startup, apply_macos_blur)
        // Start the app and run the game loop
        .run();
}

// Setup function that runs once when the app starts
fn setup(mut commands: Commands) {
    // Spawn a 2D camera - required for Bevy to render anything
    commands.spawn(Camera2dBundle::default());
}

// This function only compiles on macOS (ignored on other platforms)
#[cfg(target_os = "macos")]
fn apply_macos_blur(
    // Query to find the primary window entity
    mut windows: Query<Entity, With<PrimaryWindow>>,
    // NonSend resource that holds references to actual winit windows
    // NonSend means this can only be accessed from the main thread
    winit_windows: NonSend<WinitWindows>,
) {
    // Import macOS-specific Cocoa framework types
    use cocoa::base::id;
    // Import Objective-C runtime for calling macOS APIs
    use objc::{class, msg_send, sel, sel_impl};
    // Import raw window handle trait to access platform-specific window data
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    
    // Iterate through all primary windows (usually just one)
    for entity in windows.iter_mut() {
        // Try to get the actual winit window from the entity
        if let Some(winit_window) = winit_windows.get_window(entity) {
            // Try to get the raw window handle
            if let Ok(handle) = winit_window.window_handle() {
                // Check if this is an AppKit (macOS) window handle
                if let RawWindowHandle::AppKit(appkit_handle) = handle.as_raw() {
                    // All macOS API calls must be in an unsafe block
                    unsafe {
                        // Get the NSView pointer from the window handle
                        // NSView is the macOS view object that represents the window's content
                        let ns_view = appkit_handle.ns_view.as_ptr() as id;
                        
                        // Get the NSWindow (the actual window) from the view
                        // This sends the "window" message to the view object
                        let ns_window: id = msg_send![ns_view, window];
                        
                        // Create an NSVisualEffectView - this is Apple's API for blur effects
                        // First, get the NSVisualEffectView class
                        let ns_visual_effect_view_class = class!(NSVisualEffectView);
                        // Allocate memory for a new NSVisualEffectView instance
                        let visual_effect_view: id = msg_send![ns_visual_effect_view_class, alloc];
                        // Initialize the allocated NSVisualEffectView
                        let visual_effect_view: id = msg_send![visual_effect_view, init];
                        
                        // Set the blur material/style
                        // Material options: 1=Light, 2=Dark, 4=Sidebar, 9=HeaderView (strong), 11=Sheet, 16=HUD
                        // 9 gives a strong, pronounced blur effect
                        let _: () = msg_send![visual_effect_view, setMaterial: 9];
                        
                        // Set blending mode to 0 (behind window)
                        // This means the effect blurs what's behind the window, not what's inside it
                        let _: () = msg_send![visual_effect_view, setBlendingMode: 0];
                        
                        // Set state to 1 (active)
                        // This ensures the blur effect is always active
                        let _: () = msg_send![visual_effect_view, setState: 1];
                        
                        // Get the window's content view (where all window content is drawn)
                        let content_view: id = msg_send![ns_window, contentView];
                        // Get the frame (position and size) of the content view
                        let frame: cocoa::foundation::NSRect = msg_send![content_view, frame];
                        // Set the visual effect view to match the content view's frame
                        let _: () = msg_send![visual_effect_view, setFrame: frame];
                        
                        // Set autoresizing mask to 18 (binary: 10010)
                        // This means: resize width (bit 1) + resize height (bit 4)
                        // So the blur effect automatically resizes when the window is resized
                        let _: () = msg_send![visual_effect_view, setAutoresizingMask: 18];
                        
                        // Add the visual effect view as a subview of the content view
                        // positioned:1 means NSWindowBelow (behind other content)
                        // relativeTo:0 means nil (no specific view to position relative to)
                        // This places the blur effect at the very back, behind everything else
                        let _: () = msg_send![content_view, addSubview:visual_effect_view positioned:1 relativeTo:0];
                        
                        // Log success message to the console
                        info!("Blur effect applied!");
                    }
                }
            }
        }
    }
}

// This function compiles on non-macOS platforms (Windows, Linux, etc.)
#[cfg(not(target_os = "macos"))]
fn apply_macos_blur() {
    // Warn the user that blur effects only work on macOS
    warn!("Blur effect only available on macOS");
}
