#import <CoreFoundation/CoreFoundation.h>
#import <Foundation/Foundation.h>
#import <dispatch/dispatch.h>

// On recent macOS, DCSCopyAvailableDictionaries() returns an NSSet bridged as CFTypeRef — not a CFArray.
typedef const struct __DCSDictionary *DCSDictionaryRef;

extern CFTypeRef DCSCopyAvailableDictionaries(void);
extern CFStringRef DCSCopyTextDefinition(DCSDictionaryRef _Nullable dict, CFStringRef str, CFRange range);
extern CFStringRef DCSDictionaryGetName(DCSDictionaryRef dict);

static void dcs_perform_sync_on_main(void (^block)(void)) {
    if ([NSThread isMainThread]) {
        block();
    } else {
        dispatch_sync(dispatch_get_main_queue(), block);
    }
}

/// German–English resources on macOS are not always named with both substrings (e.g. "Oxford German Dictionary").
static BOOL dcs_isGermanEnglish(NSString *n) {
    if ([n localizedStandardContainsString:@"German"] && [n localizedStandardContainsString:@"English"])
        return YES;
    if ([n localizedStandardContainsString:@"Oxford German Dictionary"])
        return YES;
    return NO;
}

static BOOL dcs_isGermanExplanatory(NSString *n) {
    if (dcs_isGermanEnglish(n))
        return NO;
    if ([n localizedStandardContainsString:@"Duden"])
        return YES;
    if ([n localizedStandardContainsString:@"German"])
        return YES;
    if ([n localizedStandardContainsString:@"Deutsches"])
        return YES;
    return NO;
}

static int dcs_copyCFString(CFStringRef s, char *out, size_t cap) {
    if (!s || !out || cap < 2)
        return 2;
    if (!CFStringGetCString(s, out, cap, kCFStringEncodingUTF8))
        return 3;
    return 0;
}

/// Builds a stable NSArray of dictionary objects (any order except we preserve fast-enumeration order).
static DCSDictionaryRef dcs_dictionary_from_id(id o) {
    void *p = (__bridge void *)o;
    return (DCSDictionaryRef)p;
}

static NSArray *dcs_dictionary_objects_copy(CFTypeRef heap) {
    if (!heap)
        return nil;
    id collection = (__bridge id)heap;
    NSMutableArray *objects = [NSMutableArray array];
    for (id o in collection) {
        [objects addObject:o];
    }
    return objects;
}

int dcs_list_dictionaries(char *out, size_t out_len) {
    if (!out || out_len < 2)
        return 2;

    __block int result = 2;
    dcs_perform_sync_on_main(^{
        @try {
            CFTypeRef heap = DCSCopyAvailableDictionaries();
            if (!heap) {
                result = 1;
                return;
            }
            NSArray *objects = dcs_dictionary_objects_copy(heap);
            CFRelease(heap);
            if (!objects) {
                result = 1;
                return;
            }
            out[0] = '\0';
            size_t used = 0;
            for (id o in objects) {
                DCSDictionaryRef d = dcs_dictionary_from_id(o);
                CFStringRef name = DCSDictionaryGetName(d);
                if (!name)
                    continue;
                char line[4096];
                if (!CFStringGetCString(name, line, sizeof(line), kCFStringEncodingUTF8))
                    continue;
                size_t ll = strlen(line);
                if (used + ll + 2 > out_len) {
                    result = 3;
                    return;
                }
                if (used > 0)
                    out[used++] = '\n';
                memcpy(out + used, line, ll + 1);
                used += ll;
            }
            result = 0;
        } @catch (__unused NSException *exc) {
            result = 9;
        }
    });
    return result;
}

int dcs_lookup_de(const char *word, char *out, size_t out_len) {
    if (!word || !out || out_len < 2)
        return 2;

    __block int result = 1;
    dcs_perform_sync_on_main(^{
        @try {
            NSString *nsw = [NSString stringWithUTF8String:word];
            if (!nsw.length) {
                result = 2;
                return;
            }
            CFStringRef cfw = (__bridge CFStringRef)nsw;
            CFRange range = CFRangeMake(0, CFStringGetLength(cfw));

            CFTypeRef heap = DCSCopyAvailableDictionaries();
            if (!heap) {
                result = 1;
                return;
            }
            NSArray *objects = dcs_dictionary_objects_copy(heap);
            CFRelease(heap);
            if (!objects.count) {
                result = 1;
                return;
            }

            NSMutableSet *seen = [NSMutableSet set];
            NSMutableArray *order = [NSMutableArray array];
            NSUInteger count = objects.count;

            for (NSUInteger i = 0; i < count; i++) {
                DCSDictionaryRef d = dcs_dictionary_from_id(objects[i]);
                CFStringRef nm = DCSDictionaryGetName(d);
                if (!nm)
                    continue;
                NSString *name = (__bridge NSString *)nm;
                if (dcs_isGermanExplanatory(name) && [name localizedStandardContainsString:@"Duden"]) {
                    [order addObject:@(i)];
                    [seen addObject:@(i)];
                }
            }
            for (NSUInteger i = 0; i < count; i++) {
                if ([seen containsObject:@(i)])
                    continue;
                DCSDictionaryRef d = dcs_dictionary_from_id(objects[i]);
                CFStringRef nm = DCSDictionaryGetName(d);
                if (!nm)
                    continue;
                NSString *name = (__bridge NSString *)nm;
                if (dcs_isGermanExplanatory(name))
                    [order addObject:@(i)];
            }

            for (NSNumber *idx in order) {
                NSUInteger i = (NSUInteger)[idx unsignedIntegerValue];
                DCSDictionaryRef d = dcs_dictionary_from_id(objects[i]);
                CFStringRef def = DCSCopyTextDefinition(d, cfw, range);
                if (def) {
                    result = dcs_copyCFString(def, out, out_len);
                    CFRelease(def);
                    return;
                }
            }

            CFStringRef def0 = DCSCopyTextDefinition(NULL, cfw, range);
            if (def0) {
                result = dcs_copyCFString(def0, out, out_len);
                CFRelease(def0);
                return;
            }
            result = 1;
        } @catch (__unused NSException *exc) {
            result = 9;
        }
    });
    return result;
}

int dcs_lookup_ge(const char *word, char *out, size_t out_len) {
    if (!word || !out || out_len < 2)
        return 2;

    __block int result = 1;
    dcs_perform_sync_on_main(^{
        @try {
            NSString *nsw = [NSString stringWithUTF8String:word];
            if (!nsw.length) {
                result = 2;
                return;
            }
            CFStringRef cfw = (__bridge CFStringRef)nsw;
            CFRange range = CFRangeMake(0, CFStringGetLength(cfw));

            CFTypeRef heap = DCSCopyAvailableDictionaries();
            if (!heap) {
                result = 1;
                return;
            }
            NSArray *objects = dcs_dictionary_objects_copy(heap);
            CFRelease(heap);

            for (id o in objects) {
                DCSDictionaryRef d = dcs_dictionary_from_id(o);
                CFStringRef nm = DCSDictionaryGetName(d);
                if (!nm)
                    continue;
                NSString *name = (__bridge NSString *)nm;
                if (dcs_isGermanEnglish(name)) {
                    CFStringRef def = DCSCopyTextDefinition(d, cfw, range);
                    if (def) {
                        result = dcs_copyCFString(def, out, out_len);
                        CFRelease(def);
                        return;
                    }
                }
            }
            result = 1;
        } @catch (__unused NSException *exc) {
            result = 9;
        }
    });
    return result;
}
