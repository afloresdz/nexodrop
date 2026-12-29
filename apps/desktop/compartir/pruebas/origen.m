// Hace de otra app que comparte: origen <archivo|enlace|texto>. Dice qué hay en su menú Compartir y elige NexoDrop.
// Con «ventanas», dice las que tiene abiertas NexoDrop.
#import <AppKit/AppKit.h>

@interface Origen : NSObject <NSApplicationDelegate, NSSharingServiceDelegate>
@end
@implementation Origen
- (void)applicationDidFinishLaunching:(NSNotification *)n {
    NSWindow *w = [[NSWindow alloc] initWithContentRect:NSMakeRect(200, 200, 400, 300) styleMask:NSWindowStyleMaskTitled backing:NSBackingStoreBuffered defer:NO];
    [w makeKeyAndOrderFront:nil];
    [NSApp activateIgnoringOtherApps:YES];
    NSString *what = NSProcessInfo.processInfo.arguments[1];
    id item = [what hasPrefix:@"/"] ? [NSURL fileURLWithPath:what] : [what hasPrefix:@"http"] ? [NSURL URLWithString:what] : what;
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
    NSArray<NSSharingService *> *all = [NSSharingService sharingServicesForItems:@[item]];
#pragma clang diagnostic pop
    printf("en el menú: %s\n", [[all valueForKey:@"title"] componentsJoinedByString:@", "].UTF8String);
    NSSharingService *ours = nil;
    for (NSSharingService *s in all) if ([s.title isEqual:@"NexoDrop"]) ours = s;
    if (!ours) { printf("MAL  NexoDrop no está en el menú\n"); exit(2); }
    ours.delegate = self;
    [ours performWithItems:@[item]];
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 20 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{ printf("MAL  no contesta\n"); exit(3); });
}
- (void)sharingService:(NSSharingService *)s didShareItems:(NSArray *)items { printf("bien compartido\n"); exit(0); }
- (void)sharingService:(NSSharingService *)s didFailToShareItems:(NSArray *)items error:(NSError *)e { printf("MAL  %s\n", e.description.UTF8String); exit(4); }
@end

int main(void) {
    @autoreleasepool {
        setvbuf(stdout, NULL, _IONBF, 0);
        if ([NSProcessInfo.processInfo.arguments[1] isEqual:@"ventanas"]) {
            for (NSDictionary *w in CFBridgingRelease(CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly, kCGNullWindowID))) {
                NSDictionary *box = w[(id)kCGWindowBounds];
                if ([w[(id)kCGWindowOwnerName] isEqual:@"NexoDrop"] && [box[@"Height"] intValue] > 100) printf("%dx%d ", [box[@"Width"] intValue], [box[@"Height"] intValue]);
            }
            return 0;
        }
        static Origen *o; o = [Origen new];
        NSApplication.sharedApplication.delegate = o;
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        [NSApp run];
    }
}
