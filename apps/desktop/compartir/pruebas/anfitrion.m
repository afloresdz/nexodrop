// EXPERIMENTO: hace de NexoDrop y apunta lo que le llega.
#import <AppKit/AppKit.h>
@interface A : NSObject <NSApplicationDelegate>
@end
static void say(NSString *s) { FILE *f = fopen("/tmp/recibido.log", "a"); fprintf(f, "%s\n", s.UTF8String); fclose(f); }
@implementation A
- (void)board:(NSString *)when {
    NSPasteboard *b = [NSPasteboard pasteboardWithName:@"app.nexo.desktop.compartir"];
    say([NSString stringWithFormat:@"%@ portapapeles propio: %@ (%@)", when, [b stringForType:NSPasteboardTypeString], b.types]);
}
- (void)applicationDidFinishLaunching:(NSNotification *)n { say(@"arranca"); [self board:@"al arrancar"]; }
- (BOOL)applicationShouldHandleReopen:(NSApplication *)a hasVisibleWindows:(BOOL)v { [self board:@"al reabrir"]; return YES; }
- (void)application:(NSApplication *)a openURLs:(NSArray<NSURL *> *)urls {
    for (NSURL *u in urls) { NSError *e; NSData *d = u.fileURL ? [NSData dataWithContentsOfURL:u options:0 error:&e] : nil; say([NSString stringWithFormat:@"abre %@: %lu bytes %@", u, d.length, e ?: @""]); }
}
@end
int main(void) { @autoreleasepool { static A *a; a = [A new]; NSApplication.sharedApplication.delegate = a; [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory]; [NSApp run]; } }
