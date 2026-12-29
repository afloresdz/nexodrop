// NexoDrop en el menú Compartir del Mac. macOS solo admite ahí una extensión como esta, que va dentro de la app y corre
// aparte y encerrada. No decide nada: recoge lo compartido, se lo da a NexoDrop, que pregunta a quién, y termina.
#import <AppKit/AppKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#import <os/log.h>

/// Los textos y enlaces van por un portapapeles propio; el de la persona no se toca.
static NSString *const kBoard = @"app.nexo.desktop.compartir";

@interface Compartir : NSViewController
@end

@implementation Compartir {
    NSMutableArray<NSURL *> *_files;
    NSString *_link, *_text;
}

// Sin ventana propia: la que pregunta a quién es la de NexoDrop.
- (void)loadView {
    self.view = [[NSView alloc] initWithFrame:NSMakeRect(0, 0, 1, 1)];
}

- (void)beginRequestWithExtensionContext:(NSExtensionContext *)context {
    [super beginRequestWithExtensionContext:context];
    _files = [NSMutableArray new];
    [self clean];
    dispatch_group_t all = dispatch_group_create();
    for (NSExtensionItem *item in context.inputItems) {
        for (NSItemProvider *one in item.attachments) [self take:one into:all];
        // Lo seleccionado en un texto puede venir sin adjuntos.
        if (!item.attachments.count && item.attributedContentText.length) _text = item.attributedContentText.string;
    }
    dispatch_group_notify(all, dispatch_get_main_queue(), ^{ [self give:context]; });
}

- (void)take:(NSItemProvider *)one into:(dispatch_group_t)all {
    void (^load)(NSString *, void (^)(id)) = ^(NSString *type, void (^then)(id)) {
        dispatch_group_enter(all);
        [one loadItemForTypeIdentifier:type options:nil completionHandler:^(id<NSSecureCoding> got, NSError *error) {
            if (error) os_log_error(OS_LOG_DEFAULT, "no se puede leer %{public}@: %{public}@", type, error);
            dispatch_async(dispatch_get_main_queue(), ^{ then(got); dispatch_group_leave(all); });
        }];
    };
    NSURL * (^url)(id) = ^NSURL *(id got) {
        if ([got isKindOfClass:NSURL.class]) return got;
        return [got isKindOfClass:NSData.class] ? [NSURL URLWithDataRepresentation:got relativeToURL:nil] : nil;
    };
    if ([one hasItemConformingToTypeIdentifier:UTTypeFileURL.identifier]) {
        load(UTTypeFileURL.identifier, ^(id got) { if (url(got)) [self->_files addObject:url(got)]; });
    } else if ([one hasItemConformingToTypeIdentifier:UTTypeURL.identifier]) {
        load(UTTypeURL.identifier, ^(id got) { self->_link = url(got).absoluteString ?: self->_link; });
    } else if ([one hasItemConformingToTypeIdentifier:UTTypePlainText.identifier]) {
        load(UTTypePlainText.identifier, ^(id got) {
            if ([got isKindOfClass:NSData.class]) got = [[NSString alloc] initWithData:got encoding:NSUTF8StringEncoding];
            if ([got isKindOfClass:NSString.class]) self->_text = got;
        });
    } else if (one.registeredTypeIdentifiers.count) {
        // Algo que aún no es un archivo, como una foto de Fotos o una captura: se guarda para poder enviarlo.
        dispatch_group_enter(all);
        [one loadFileRepresentationForTypeIdentifier:one.registeredTypeIdentifiers.firstObject completionHandler:^(NSURL *from, NSError *error) {
            NSURL *kept = from ? [self keep:from] : nil;
            if (!kept) os_log_error(OS_LOG_DEFAULT, "no se puede guardar %{public}@: %{public}@", one.registeredTypeIdentifiers, error);
            dispatch_async(dispatch_get_main_queue(), ^{ if (kept) [self->_files addObject:kept]; dispatch_group_leave(all); });
        }];
    }
}

/// Lo guardado otros días ya se envió.
- (void)clean {
    NSFileManager *disk = NSFileManager.defaultManager;
    NSURL *tmp = [NSURL fileURLWithPath:NSTemporaryDirectory()];
    for (NSURL *old in [disk contentsOfDirectoryAtURL:tmp includingPropertiesForKeys:@[NSURLCreationDateKey] options:0 error:nil]) {
        NSDate *when;
        if ([old getResourceValue:&when forKey:NSURLCreationDateKey error:nil] && when.timeIntervalSinceNow < -86400) [disk removeItemAtURL:old error:nil];
    }
}

/// El original desaparece en cuanto se vuelve de la llamada.
- (NSURL *)keep:(NSURL *)from {
    NSURL *dir = [[NSURL fileURLWithPath:NSTemporaryDirectory()] URLByAppendingPathComponent:NSUUID.UUID.UUIDString];
    NSURL *to = [dir URLByAppendingPathComponent:from.lastPathComponent];
    NSFileManager *disk = NSFileManager.defaultManager;
    return [disk createDirectoryAtURL:dir withIntermediateDirectories:YES attributes:nil error:nil] && [disk copyItemAtURL:from toURL:to error:nil] ? to : nil;
}

- (void)give:(NSExtensionContext *)context {
    // NexoDrop.app/Contents/PlugIns/Compartir.appex
    NSURL *app = NSBundle.mainBundle.bundleURL.URLByDeletingLastPathComponent.URLByDeletingLastPathComponent.URLByDeletingLastPathComponent;
    NSWorkspaceOpenConfiguration *how = [NSWorkspaceOpenConfiguration configuration];
    void (^end)(NSRunningApplication *, NSError *) = ^(NSRunningApplication *running, NSError *error) {
        if (error) os_log_error(OS_LOG_DEFAULT, "NexoDrop no se abre: %{public}@", error);
        dispatch_async(dispatch_get_main_queue(), ^{
            if (error) [context cancelRequestWithError:error];
            else [context completeRequestReturningItems:@[] completionHandler:nil];
        });
    };
    if (_files.count) {
        // Así macOS sabe que es la persona quien le da estos archivos, y no pregunta por la carpeta en la que están.
        [NSWorkspace.sharedWorkspace openURLs:_files withApplicationAtURL:app configuration:how completionHandler:end];
        return;
    }
    NSString *words = _link ?: _text;
    if (!words.length) return end(nil, [NSError errorWithDomain:NSCocoaErrorDomain code:NSUserCancelledError userInfo:nil]);
    NSPasteboard *board = [NSPasteboard pasteboardWithName:kBoard];
    [board clearContents];
    [board setString:words forType:NSPasteboardTypeString];
    [NSWorkspace.sharedWorkspace openApplicationAtURL:app configuration:how completionHandler:end];
}

@end
